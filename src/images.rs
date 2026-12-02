//! Variants of the pictures in the asset library: smaller or cropped copies, made the first time a
//! page asks for one and kept from then on.

use std::io::Cursor;

use hmac::{Hmac, KeyInit, Mac};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader, Limits};
use laravel::view::minijinja::value::{Kwargs, Value};
use laravel::view::minijinja::{Error, ErrorKind};
use sha2::Sha256;

/// The longest side a variant may have, in pixels.
pub const MAX_SIDE: u32 = 4000;

/// The disk that keeps the variants once they're made.
pub const DISK: &str = "local";

const DEFAULT_QUALITY: u8 = 82;

/// The file types a variant can be saved as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Jpeg,
    Png,
    Webp,
}

impl Format {
    /// The format a variant gets when a template doesn't ask for one: the picture's own if it can
    /// be written, PNG otherwise.
    pub fn of(mime: &str) -> Option<Self> {
        match mime {
            "image/jpeg" => Some(Self::Jpeg),
            "image/png" | "image/bmp" => Some(Self::Png),
            "image/webp" => Some(Self::Webp),
            // An animated GIF would lose its motion and an SVG has no pixels, so neither gets variants.
            _ => None,
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        match name {
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "png" => Some(Self::Png),
            "webp" => Some(Self::Webp),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
        }
    }
}

/// How a variant differs from the picture it's made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Variant {
    /// The part of the picture the variant is made of, as its left and top edge and its width
    /// and height in the picture's own pixels. Without one, that's the whole picture.
    pub crop: Option<[u32; 4]>,
    /// With a width and a height the picture is cropped to fill both; with one of them it keeps
    /// its shape.
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// The point that stays in view when the picture is cropped to another shape, in percent from
    /// the top left of the part the variant is made of.
    pub focus: (u8, u8),
    pub format: Format,
    /// How much detail a JPEG keeps, from 1 to 100.
    pub quality: u8,
}

impl Variant {
    pub fn new(format: Format) -> Self {
        Self {
            crop: None,
            width: None,
            height: None,
            focus: (50, 50),
            format,
            quality: DEFAULT_QUALITY,
        }
    }

    /// The variant's file name, which says everything about it, such as `w800-h600-f50x50-q82.jpg`.
    pub fn name(&self) -> String {
        let mut parts = Vec::new();

        if let Some([left, top, width, height]) = self.crop {
            parts.push(format!("c{left}_{top}_{width}_{height}"));
        }

        if let Some(width) = self.width {
            parts.push(format!("w{width}"));
        }

        if let Some(height) = self.height {
            parts.push(format!("h{height}"));
        }

        parts.push(format!("f{}x{}", self.focus.0, self.focus.1));
        parts.push(format!("q{}", self.quality));

        format!("{}.{}", parts.join("-"), self.format.extension())
    }

    /// Reads a variant back from its file name.
    pub fn parse(name: &str) -> Option<Self> {
        let (parts, extension) = name.rsplit_once('.')?;
        let mut variant = Self::new(Format::named(extension)?);

        for part in parts.split('-') {
            let (kind, value) = part.split_at_checked(1)?;

            match kind {
                "c" => {
                    let numbers: Vec<u32> = value
                        .split('_')
                        .map(|number| number.parse().ok())
                        .collect::<Option<_>>()?;
                    let crop: [u32; 4] = numbers.try_into().ok()?;

                    variant.crop = (crop[2] > 0 && crop[3] > 0).then_some(crop);
                    variant.crop?;
                }
                "w" => variant.width = Some(side(value)?),
                "h" => variant.height = Some(side(value)?),
                "q" => variant.quality = value.parse().ok().filter(|quality| (1..=100).contains(quality))?,
                "f" => {
                    let (x, y) = value.split_once('x')?;
                    let percent = |text: &str| text.parse::<u8>().ok().filter(|percent| *percent <= 100);

                    variant.focus = (percent(x)?, percent(y)?);
                }
                _ => return None,
            }
        }

        // Only names this module writes are read, so every variant has one address.
        (variant.name() == name && (variant.width.is_some() || variant.height.is_some())).then_some(variant)
    }

    /// The address the variant of an asset is served at.
    ///
    /// The address is signed with the application's key, so visitors can't ask for sizes no
    /// template uses and make the server work for nothing.
    pub fn url(&self, asset: i64) -> laravel::Result<String> {
        let name = self.name();

        Ok(format!("/img/{asset}/{}/{name}", signature(asset, &name)?))
    }

    /// Makes the variant from a picture's file.
    pub fn render(&self, picture: &[u8]) -> laravel::Result<Vec<u8>> {
        let picture = decode(picture)?;
        let picture = match self.crop {
            // A crop that reaches past the picture's edges is cut back to what's there.
            Some([left, top, width, height]) if left < picture.width() && top < picture.height() => picture.crop_imm(
                left,
                top,
                width.min(picture.width() - left),
                height.min(picture.height() - top),
            ),
            _ => picture,
        };
        let (width, height) = self.size_for(picture.width(), picture.height());

        let sized = match (self.width, self.height) {
            (Some(_), Some(_)) => {
                let (left, top, crop_width, crop_height) =
                    crop_around(self.focus, (picture.width(), picture.height()), (width, height));

                picture
                    .crop_imm(left, top, crop_width, crop_height)
                    .resize_exact(width, height, FilterType::Lanczos3)
            }
            _ => picture.resize_exact(width, height, FilterType::Lanczos3),
        };

        let mut file = Cursor::new(Vec::new());

        match self.format {
            // JPEG has no transparency, so the picture is written without it.
            Format::Jpeg => DynamicImage::ImageRgb8(sized.to_rgb8())
                .write_with_encoder(JpegEncoder::new_with_quality(&mut file, self.quality))
                .map_err(failed)?,
            Format::Png => sized.write_to(&mut file, ImageFormat::Png).map_err(failed)?,
            Format::Webp => DynamicImage::ImageRgba8(sized.to_rgba8())
                .write_to(&mut file, ImageFormat::WebP)
                .map_err(failed)?,
        }

        Ok(file.into_inner())
    }

    /// The size the variant really gets. A picture is never made larger than it is.
    fn size_for(&self, width: u32, height: u32) -> (u32, u32) {
        let scaled = |side: u32, by: u32, of: u32| {
            u32::try_from((u64::from(side) * u64::from(by)).div_ceil(u64::from(of.max(1))))
                .unwrap_or(u32::MAX)
                .max(1)
        };

        match (self.width, self.height) {
            (Some(wanted_width), Some(wanted_height)) => {
                if wanted_width <= width && wanted_height <= height {
                    (wanted_width, wanted_height)
                } else if u64::from(width) * u64::from(wanted_height) <= u64::from(height) * u64::from(wanted_width) {
                    // The picture is too small: keep the wanted shape at the largest size it allows.
                    (width, scaled(width, wanted_height, wanted_width).min(height))
                } else {
                    (scaled(height, wanted_width, wanted_height).min(width), height)
                }
            }
            (Some(wanted), None) => {
                let wanted = wanted.min(width);

                (wanted, scaled(height, wanted, width))
            }
            (None, Some(wanted)) => {
                let wanted = wanted.min(height);

                (scaled(width, wanted, height), wanted)
            }
            (None, None) => (width, height),
        }
    }
}

/// The part of a picture that's kept when it's cropped to another shape: as large as possible,
/// and as close around the focal point as the picture's edges allow.
fn crop_around(
    focus: (u8, u8),
    (width, height): (u32, u32),
    (to_width, to_height): (u32, u32),
) -> (u32, u32, u32, u32) {
    let (crop_width, crop_height) = if u64::from(width) * u64::from(to_height) > u64::from(height) * u64::from(to_width)
    {
        let crop_width = u64::from(height) * u64::from(to_width) / u64::from(to_height.max(1));

        (u32::try_from(crop_width).unwrap_or(width).clamp(1, width), height)
    } else {
        let crop_height = u64::from(width) * u64::from(to_height) / u64::from(to_width.max(1));

        (width, u32::try_from(crop_height).unwrap_or(height).clamp(1, height))
    };

    let start = |percent: u8, full: u32, part: u32| {
        let center = u64::from(full) * u64::from(percent) / 100;
        let start = center.saturating_sub(u64::from(part) / 2);

        u32::try_from(start).unwrap_or(0).min(full - part)
    };

    (
        start(focus.0, width, crop_width),
        start(focus.1, height, crop_height),
        crop_width,
        crop_height,
    )
}

/// The `image(picture, width=…, height=…, format=…, quality=…)` function of the site's templates:
/// the address of a variant of a picture from an image field.
///
/// A picture no variant can be made of, such as an SVG, answers with its own address, so
/// templates don't need to tell them apart.
pub fn for_template(picture: Value, options: Kwargs) -> Result<String, Error> {
    let wrong = |message: String| Error::new(ErrorKind::InvalidOperation, message);
    let side = |name: &'static str| -> Result<Option<u32>, Error> {
        match options.get::<Option<u32>>(name)? {
            Some(side) if !(1..=MAX_SIDE).contains(&side) => {
                Err(wrong(format!("image(): `{name}` is between 1 and {MAX_SIDE}")))
            }
            side => Ok(side),
        }
    };

    let width = side("width")?;
    let height = side("height")?;
    let format = options.get::<Option<String>>("format")?;
    let quality = options.get::<Option<u8>>("quality")?;

    options.assert_all_used()?;

    let own = picture
        .get_attr("url")
        .ok()
        .and_then(|url| url.as_str().map(str::to_owned))
        .unwrap_or_default();
    let text = |name: &str| {
        picture
            .get_attr(name)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
    };
    let number = |name: &str| picture.get_attr(name).ok().and_then(|value| i64::try_from(value).ok());

    let (Some(asset), Some(source)) = (number("id"), text("type").as_deref().and_then(Format::of)) else {
        return Ok(own);
    };

    let cropped = picture
        .get_attr("crop")
        .is_ok_and(|crop| !crop.is_none() && !crop.is_undefined());

    // The file itself does as long as nothing about it is to change.
    if width.is_none() && height.is_none() && format.is_none() && !cropped {
        return Ok(own);
    }

    let mut variant = Variant::new(match format.as_deref() {
        Some(name) => {
            Format::named(name).ok_or_else(|| wrong("image(): `format` is \"jpg\", \"png\", or \"webp\"".to_owned()))?
        }
        None => source,
    });
    let percent = |name: &str| {
        number(name)
            .and_then(|percent| u8::try_from(percent).ok())
            .unwrap_or(50)
            .min(100)
    };

    variant.crop = picture
        .get_attr("crop")
        .ok()
        .and_then(|crop| crop.try_iter().ok())
        .and_then(|sides| sides.map(|side| u32::try_from(side).ok()).collect::<Option<Vec<u32>>>())
        .and_then(|sides| <[u32; 4]>::try_from(sides).ok());
    variant.width = width;
    variant.height = height;
    variant.focus = (percent("focus_x"), percent("focus_y"));

    if let Some(quality) = quality {
        if !(1..=100).contains(&quality) {
            return Err(wrong("image(): `quality` is between 1 and 100".to_owned()));
        }

        variant.quality = quality;
    }

    // Without a width or a height the picture keeps its size and only changes its format.
    if variant.width.is_none() && variant.height.is_none() {
        variant.width = number("width")
            .and_then(|width| u32::try_from(width).ok())
            .map(|width| width.clamp(1, MAX_SIDE));
    }

    if variant.width.is_none() && variant.height.is_none() {
        return Ok(own);
    }

    variant.url(asset).map_err(|error| wrong(error.to_string()))
}

/// A picture's width and height in pixels, if the file is a picture this module can read.
pub fn dimensions(picture: &[u8]) -> Option<(u32, u32)> {
    ImageReader::new(Cursor::new(picture))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()
}

/// Whether a variant's address carries the signature this application gives it.
pub fn is_signed(asset: i64, name: &str, given: &str) -> bool {
    // Comparing every byte keeps the time from telling how much of a guess was right.
    signature(asset, name).is_ok_and(|expected| {
        expected.len() == given.len() && expected.bytes().zip(given.bytes()).fold(0, |all, (a, b)| all | (a ^ b)) == 0
    })
}

/// Where the variants of an asset are kept on [`DISK`].
pub fn folder(asset: i64) -> String {
    format!("asset-variants/{asset}")
}

fn signature(asset: i64, name: &str) -> laravel::Result<String> {
    let key = laravel::config()
        .app
        .key
        .clone()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| laravel::Error::msg("picture variants need `APP_KEY` to be set"))?;

    let mut mac =
        Hmac::<Sha256>::new_from_slice(key.as_bytes()).map_err(|error| laravel::Error::msg(error.to_string()))?;

    mac.update(format!("{asset}/{name}").as_bytes());

    Ok(mac.finalize().into_bytes()[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn decode(picture: &[u8]) -> laravel::Result<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(picture))
        .with_guessed_format()
        .map_err(failed)?;
    let mut limits = Limits::default();

    // A small file can claim to be an enormous picture; this bounds the memory decoding may take.
    limits.max_image_width = Some(20_000);
    limits.max_image_height = Some(20_000);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);

    reader.decode().map_err(failed)
}

fn side(text: &str) -> Option<u32> {
    text.parse().ok().filter(|side| (1..=MAX_SIDE).contains(side))
}

fn failed(error: impl std::fmt::Display) -> laravel::Error {
    laravel::Error::msg(format!("the picture couldn't be processed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variant_is_read_back_from_its_name() {
        let mut variant = Variant::new(Format::Webp);
        variant.width = Some(800);
        variant.height = Some(600);
        variant.focus = (20, 75);

        assert_eq!(variant.name(), "w800-h600-f20x75-q82.webp");
        assert_eq!(Variant::parse(&variant.name()), Some(variant));

        variant.crop = Some([10, 0, 300, 200]);

        assert_eq!(variant.name(), "c10_0_300_200-w800-h600-f20x75-q82.webp");
        assert_eq!(Variant::parse(&variant.name()), Some(variant));

        for name in [
            "f50x50-q82.jpg",
            "w0-f50x50-q82.jpg",
            "w99999-f50x50-q82.jpg",
            "w800-q82.jpg",
            "w800-f50x50-q82.gif",
            "../w8-f5x5-q8.jpg",
            "c1_2_3-w8-f50x50-q82.jpg",
            "c1_2_0_4-w8-f50x50-q82.jpg",
        ] {
            assert_eq!(Variant::parse(name), None, "{name}");
        }
    }

    #[test]
    fn a_picture_is_never_made_larger() {
        let mut variant = Variant::new(Format::Png);
        variant.width = Some(400);

        assert_eq!(variant.size_for(1000, 500), (400, 200));
        assert_eq!(variant.size_for(200, 100), (200, 100));

        variant.height = Some(400);

        assert_eq!(variant.size_for(1000, 500), (400, 400));
        assert_eq!(variant.size_for(300, 200), (200, 200));
    }

    #[test]
    fn cropping_stays_around_the_focal_point() {
        // A wide picture cropped to a square keeps its full height.
        assert_eq!(crop_around((50, 50), (1000, 500), (100, 100)), (250, 0, 500, 500));
        assert_eq!(crop_around((0, 50), (1000, 500), (100, 100)), (0, 0, 500, 500));
        assert_eq!(crop_around((100, 50), (1000, 500), (100, 100)), (500, 0, 500, 500));
        assert_eq!(crop_around((50, 100), (500, 1000), (100, 100)), (0, 500, 500, 500));
    }
}
