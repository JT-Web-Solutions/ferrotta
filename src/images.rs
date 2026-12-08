//! Variants of the pictures in the asset library: smaller or cropped copies, made the first time a
//! page asks for one and kept from then on.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::Cursor;
use std::sync::LazyLock;

use hmac::{Hmac, KeyInit, Mac};
use image::codecs::avif::AvifEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader, Limits};
use laravel::cache;
use laravel::prelude::*;
use laravel::queue::{self, BatchId};
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::view::minijinja::value::{Kwargs, Value};
use laravel::view::minijinja::{Error, ErrorKind};
use sha2::Sha256;
use tokio::sync::Semaphore;

use crate::assets::Container;
use crate::config::services::Assets;
use crate::jobs::WarmPicture;
use crate::models::Asset;

/// The longest side a variant may have, in pixels.
pub const MAX_SIDE: u32 = 4000;

/// The disk that keeps the variants once they're made.
pub const DISK: &str = "local";

const DEFAULT_QUALITY: u8 = 82;

/// How much time writing an AVIF file may take, from 1 (slowest, smallest) to 10.
const AVIF_SPEED: u8 = 8;

/// The file types a variant can be saved as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Jpeg,
    Png,
    Webp,
    /// Smaller than WebP at the same quality, but far slower to write.
    Avif,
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
            "avif" => Some(Self::Avif),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Avif => "avif",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Avif => "image/avif",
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
    /// How much detail a JPEG, WebP, or AVIF file keeps, from 1 to 100.
    pub quality: u8,
    /// How often the picture's file was replaced. Each replacement gives the variants new
    /// addresses, so no browser keeps showing the old picture.
    pub version: u32,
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
            version: 0,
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

        if self.version > 0 {
            parts.push(format!("v{}", self.version));
        }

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
                "v" => variant.version = value.parse().ok().filter(|version| *version > 0)?,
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
            // The fastest settings that still beat WebP in size: a variant is made while a visitor waits.
            Format::Avif => sized
                .write_with_encoder(AvifEncoder::new_with_speed_quality(&mut file, AVIF_SPEED, self.quality))
                .map_err(failed)?,
            Format::Webp => {
                let encoded = if sized.color().has_alpha() {
                    let pixels = sized.to_rgba8();

                    webp::Encoder::from_rgba(&pixels, width, height).encode(f32::from(self.quality))
                } else {
                    let pixels = sized.to_rgb8();

                    webp::Encoder::from_rgb(&pixels, width, height).encode(f32::from(self.quality))
                };

                return Ok(encoded.to_vec());
            }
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

/// The widths a picture is offered in when a template doesn't name its own, in pixels: enough
/// steps that no screen loads much more than it shows.
const WIDTHS: [u32; 9] = [320, 480, 640, 800, 1024, 1280, 1600, 1920, 2560];

/// The width of the one copy of a picture whose size isn't known, unless the template names one.
const UNMEASURED_WIDTH: u32 = 1600;

fn wrong(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidOperation, message.into())
}

/// A picture as a template hands it over: the value of an image field.
struct Shown {
    /// The address of the file itself.
    own: String,
    alt: String,
    /// The asset and the format of its file, if variants can be made of it.
    source: Option<(i64, Format)>,
    crop: Option<[u32; 4]>,
    focus: (u8, u8),
    /// The size the picture is shown in: its crop's, or else its own.
    size: Option<(u32, u32)>,
    /// How often the picture's file was replaced.
    version: u32,
}

impl Shown {
    fn of(picture: &Value) -> Self {
        let text = |name: &str| {
            picture
                .get_attr(name)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
        };
        let number = |name: &str| picture.get_attr(name).ok().and_then(|value| i64::try_from(value).ok());
        let side = |name: &str| {
            number(name)
                .and_then(|side| u32::try_from(side).ok())
                .filter(|side| *side > 0)
        };
        let percent = |name: &str| {
            number(name)
                .and_then(|percent| u8::try_from(percent).ok())
                .unwrap_or(50)
                .min(100)
        };

        Self {
            own: text("url").unwrap_or_default(),
            alt: text("alt").unwrap_or_default(),
            source: number("id").zip(text("type").as_deref().and_then(Format::of)),
            crop: picture
                .get_attr("crop")
                .ok()
                .and_then(|crop| crop.try_iter().ok())
                .and_then(|sides| sides.map(|side| u32::try_from(side).ok()).collect::<Option<Vec<u32>>>())
                .and_then(|sides| <[u32; 4]>::try_from(sides).ok()),
            focus: (percent("focus_x"), percent("focus_y")),
            size: side("width").zip(side("height")),
            version: number("version")
                .and_then(|version| u32::try_from(version).ok())
                .unwrap_or(0),
        }
    }

    /// A picture as the site keeps it for an entry's fields.
    fn stored(picture: &serde_json::Value) -> Self {
        let text = |name: &str| picture[name].as_str().unwrap_or_default().to_owned();
        let side = |name: &str| {
            picture[name]
                .as_u64()
                .and_then(|side| u32::try_from(side).ok())
                .filter(|side| *side > 0)
        };
        let percent = |name: &str| picture[name].as_u64().map_or(50, |percent| percent.min(100) as u8);

        Self {
            own: text("url"),
            alt: text("alt"),
            source: picture["id"].as_i64().zip(Format::of(&text("type"))),
            crop: serde_json::from_value(picture["crop"].clone()).ok(),
            focus: (percent("focus_x"), percent("focus_y")),
            size: side("width").zip(side("height")),
            version: picture["version"]
                .as_u64()
                .and_then(|version| u32::try_from(version).ok())
                .unwrap_or(0),
        }
    }

    fn variant(&self, format: Format, quality: Option<u8>) -> Variant {
        let mut variant = Variant::new(format);

        variant.crop = self.crop;
        variant.focus = self.focus;
        variant.quality = quality.unwrap_or(variant.quality);
        variant.version = self.version;

        variant
    }

    /// The copies a page offers its visitors' browsers to choose from, as their addresses with
    /// the width and height each one has, smallest first.
    ///
    /// Nothing is offered for a picture no variant can be made of or whose size isn't known.
    fn candidates(&self, sizes: &Sizes) -> Result<Vec<(String, u32, u32)>, Error> {
        let (Some((asset, source)), Some((width, height))) = (self.source, self.size) else {
            return Ok(Vec::new());
        };

        // A picture is never made larger than it is, so no copy is wider than the picture allows.
        let widest = match sizes.ratio {
            Some((across, down)) => {
                let fitting = u64::from(height) * u64::from(across) / u64::from(down);

                width.min(u32::try_from(fitting).unwrap_or(width).max(1))
            }
            None => width,
        };
        let widest = widest.min(sizes.width.unwrap_or(MAX_SIDE)).min(MAX_SIDE);

        let mut widths: Vec<u32> = match &sizes.widths {
            Some(widths) => widths.clone(),
            None => WIDTHS.to_vec(),
        };

        widths.retain(|candidate| *candidate < widest);
        widths.push(widest);
        widths.sort_unstable();
        widths.dedup();

        widths
            .into_iter()
            .map(|candidate| {
                let mut variant = self.variant(sizes.format.unwrap_or(source), sizes.quality);
                let tall = |across: u32, down: u32| {
                    u32::try_from((u64::from(candidate) * u64::from(down)).div_ceil(u64::from(across)))
                        .unwrap_or(u32::MAX)
                        .max(1)
                };

                variant.width = Some(candidate);
                variant.height = sizes.ratio.map(|(across, down)| tall(across, down).min(height));

                let shown_height = variant.height.unwrap_or_else(|| tall(width, height));

                Ok((
                    variant.url(asset).map_err(|error| wrong(error.to_string()))?,
                    candidate,
                    shown_height,
                ))
            })
            .collect()
    }
}

/// What `srcset()` and `picture()` are told about the copies they offer.
struct Sizes {
    /// The widest copy, in pixels.
    width: Option<u32>,
    widths: Option<Vec<u32>>,
    /// The shape every copy is cropped to, as its width to its height.
    ratio: Option<(u32, u32)>,
    format: Option<Format>,
    quality: Option<u8>,
}

impl Sizes {
    /// Reads the options of `function`. Copies for a choice of screens are WebP files unless the
    /// template asks otherwise: far smaller than a JPEG or PNG, and every current browser shows them.
    fn of(function: &str, options: &Kwargs) -> Result<Self, Error> {
        let width = asked_side(function, "width", options)?;
        let widths = options.get::<Option<Vec<u32>>>("widths")?;

        if let Some(widths) = &widths
            && widths.iter().any(|width| !(1..=MAX_SIDE).contains(width))
        {
            return Err(wrong(format!("{function}(): `widths` are between 1 and {MAX_SIDE}")));
        }

        let ratio = match options.get::<Option<String>>("ratio")? {
            Some(ratio) => Some(
                ratio
                    .split_once([':', '/'])
                    .and_then(|(across, down)| Some((across.trim().parse().ok()?, down.trim().parse().ok()?)))
                    .filter(|(across, down): &(u32, u32)| {
                        (1..=MAX_SIDE).contains(across) && (1..=MAX_SIDE).contains(down)
                    })
                    .ok_or_else(|| wrong(format!("{function}(): `ratio` is a shape such as \"16:9\"")))?,
            ),
            None => None,
        };

        Ok(Self {
            width,
            widths,
            ratio,
            format: Some(asked_format(function, options)?.unwrap_or(Format::Webp)),
            quality: asked_quality(function, options)?,
        })
    }
}

fn asked_side(function: &str, name: &'static str, options: &Kwargs) -> Result<Option<u32>, Error> {
    match options.get::<Option<u32>>(name)? {
        Some(side) if !(1..=MAX_SIDE).contains(&side) => {
            Err(wrong(format!("{function}(): `{name}` is between 1 and {MAX_SIDE}")))
        }
        side => Ok(side),
    }
}

fn asked_format(function: &str, options: &Kwargs) -> Result<Option<Format>, Error> {
    match options.get::<Option<String>>("format")? {
        Some(name) => Format::named(&name).map(Some).ok_or_else(|| {
            wrong(format!(
                "{function}(): `format` is \"jpg\", \"png\", \"webp\", or \"avif\""
            ))
        }),
        None => Ok(None),
    }
}

fn asked_quality(function: &str, options: &Kwargs) -> Result<Option<u8>, Error> {
    match options.get::<Option<u8>>("quality")? {
        Some(quality) if !(1..=100).contains(&quality) => {
            Err(wrong(format!("{function}(): `quality` is between 1 and 100")))
        }
        quality => Ok(quality),
    }
}

/// The `image(picture, width=…, height=…, format=…, quality=…)` function of the site's templates:
/// the address of a variant of a picture from an image field.
///
/// A picture no variant can be made of, such as an SVG, answers with its own address, so
/// templates don't need to tell them apart.
pub fn for_template(picture: Value, options: Kwargs) -> Result<String, Error> {
    let width = asked_side("image", "width", &options)?;
    let height = asked_side("image", "height", &options)?;
    let format = asked_format("image", &options)?;
    let quality = asked_quality("image", &options)?;

    options.assert_all_used()?;

    let shown = Shown::of(&picture);

    let Some((asset, source)) = shown.source else {
        return Ok(shown.own);
    };

    // The file itself does as long as nothing about it is to change.
    if width.is_none() && height.is_none() && format.is_none() && shown.crop.is_none() {
        return Ok(shown.own);
    }

    let mut variant = shown.variant(format.unwrap_or(source), quality);

    variant.width = width;
    variant.height = height;

    // Without a width or a height the picture keeps its size and only changes its format.
    if variant.width.is_none() && variant.height.is_none() {
        variant.width = shown.size.map(|(width, _)| width.clamp(1, MAX_SIDE));
    }

    if variant.width.is_none() && variant.height.is_none() {
        return Ok(shown.own);
    }

    variant.url(asset).map_err(|error| wrong(error.to_string()))
}

/// The `srcset(picture, width=…, widths=[…], ratio=…, format=…, quality=…)` function of the
/// site's templates: the copies of a picture a browser may choose from, for an `srcset` attribute.
///
/// A picture no variant can be made of answers with nothing, which leaves the `src` in charge.
pub fn srcset_for_template(picture: Value, options: Kwargs) -> Result<String, Error> {
    let sizes = Sizes::of("srcset", &options)?;

    options.assert_all_used()?;

    Ok(srcset(&Shown::of(&picture).candidates(&sizes)?))
}

fn srcset(candidates: &[(String, u32, u32)]) -> String {
    candidates
        .iter()
        .map(|(url, width, _)| format!("{url} {width}w"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The `picture(picture, sizes=…, width=…, widths=[…], ratio=…, format=…, quality=…, class=…,
/// loading=…, alt=…)` function of the site's templates: a whole `<img>` tag that lets each
/// visitor's browser load the copy that fits its screen.
pub fn tag_for_template(picture: Value, options: Kwargs) -> Result<Value, Error> {
    let sizes = Sizes::of("picture", &options)?;
    let shown_at = options.get::<Option<String>>("sizes")?;
    let class = options.get::<Option<String>>("class")?;
    let loading = options.get::<Option<String>>("loading")?;
    let alt = options.get::<Option<String>>("alt")?;

    options.assert_all_used()?;

    if picture.is_none() || picture.is_undefined() {
        return Ok(Value::from_safe_string(String::new()));
    }

    Shown::of(&picture)
        .tag(&sizes, shown_at, class, loading, alt)
        .map(Value::from_safe_string)
}

/// The `<img>` tag of a picture in rich text, which no template has a say in.
pub fn tag(picture: &serde_json::Value) -> String {
    let sizes = Sizes {
        width: Some(UNMEASURED_WIDTH),
        widths: None,
        ratio: None,
        format: Some(Format::Webp),
        quality: None,
    };

    Shown::stored(picture)
        .tag(&sizes, None, None, None, None)
        .unwrap_or_default()
}

impl Shown {
    fn tag(
        self,
        sizes: &Sizes,
        shown_at: Option<String>,
        class: Option<String>,
        loading: Option<String>,
        alt: Option<String>,
    ) -> Result<String, Error> {
        let shown = self;
        let candidates = shown.candidates(sizes)?;
        let mut attributes: Vec<(&str, String)> = Vec::new();

        match candidates.last() {
            Some((url, width, height)) => {
                attributes.push(("src", url.clone()));
                attributes.push(("srcset", srcset(&candidates)));
                attributes.push(("sizes", shown_at.unwrap_or_else(|| "100vw".to_owned())));
                // The size tells the browser the picture's shape before it has loaded, so the page doesn't jump.
                attributes.push(("width", width.to_string()));
                attributes.push(("height", height.to_string()));
            }
            None => {
                // A picture that was never measured still gets one smaller copy, as wide as asked for.
                let copy = match (shown.source, shown.size) {
                    (Some((asset, source)), None) => {
                        let mut variant = shown.variant(sizes.format.unwrap_or(source), sizes.quality);

                        variant.width = Some(sizes.width.unwrap_or(UNMEASURED_WIDTH));

                        Some(variant.url(asset).map_err(|error| wrong(error.to_string()))?)
                    }
                    _ => None,
                };

                attributes.push(("src", copy.unwrap_or_else(|| shown.own.clone())));

                if let Some((width, height)) = shown.size {
                    attributes.push(("width", width.to_string()));
                    attributes.push(("height", height.to_string()));
                }
            }
        }

        attributes.push(("alt", alt.unwrap_or(shown.alt)));

        if let Some(class) = class {
            attributes.push(("class", class));
        }

        let loading = loading.unwrap_or_else(|| "lazy".to_owned());

        // A picture that's asked for right away is the one at the top of the page, usually its
        // largest. Browsers fetch it ahead of scripts and the pictures further down.
        if loading == "eager" {
            attributes.push(("fetchpriority", "high".to_owned()));
        }

        attributes.push(("loading", loading));
        attributes.push(("decoding", "async".to_owned()));

        let attributes: String = attributes
            .iter()
            .map(|(name, value)| format!(" {name}=\"{}\"", escaped(value)))
            .collect();

        Ok(format!("<img{attributes}>"))
    }
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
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
    carries(&format!("{asset}/{name}"), given)
}

/// Whether a signature is the one [`sign`] gives a text.
pub fn carries(text: &str, given: &str) -> bool {
    // Comparing every byte keeps the time from telling how much of a guess was right.
    sign(text).is_ok_and(|expected| {
        expected.len() == given.len() && expected.bytes().zip(given.bytes()).fold(0, |all, (a, b)| all | (a ^ b)) == 0
    })
}

/// How many pictures are resized at once. Each one holds its whole picture in memory, and more
/// of them than there are processors wouldn't be done any sooner.
static RESIZING: LazyLock<Semaphore> = LazyLock::new(|| {
    let processors = std::thread::available_parallelism().map_or(1, usize::from);

    Semaphore::new(processors.min(4))
});

/// A variant's file: the one kept, or else made now and kept from then on. `None` if the asset
/// or its container is gone.
pub async fn file(asset: i64, variant: &Variant) -> laravel::Result<Option<Vec<u8>>> {
    let kept = storage::disk(DISK)?;
    let path = format!("{}/{}", folder(asset), variant.name());

    if kept.exists(&path).await? {
        return Ok(Some(kept.get_with_limit(&path, u64::MAX).await?.to_vec()));
    }

    let _turn = RESIZING
        .acquire()
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    // Whoever asked for the same variant a moment earlier has made it by now.
    if kept.exists(&path).await? {
        return Ok(Some(kept.get_with_limit(&path, u64::MAX).await?.to_vec()));
    }

    let Some(asset) = Asset::find(asset).await? else {
        return Ok(None);
    };
    let Some(container) = Container::find(&asset.container).await? else {
        return Ok(None);
    };
    let limit = laravel::config().section::<Assets>().max_upload_mb.max(64) * 1024 * 1024;
    let picture = storage::disk(&container.disk)?
        .get_with_limit(&asset.path, limit)
        .await?;
    let variant = *variant;

    // Resizing keeps a processor busy, so it stays off the threads that answer requests.
    let file = tokio::task::spawn_blocking(move || variant.render(&picture))
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))??;

    kept.put(&path, file.clone()).await?;

    Ok(Some(file))
}

/// The widest copy that warming makes ahead of time. Only large screens ask for wider ones, and
/// those are made the first time one does.
const LARGEST_WARMED: u32 = 1280;

/// Where the batch of the last picture warming is noted.
const WARMING: &str = "asset-variants:warming";

/// The copies of pictures a drawn page offers, as each asset with the name of a copy, leaving
/// out those wider than warming makes.
pub fn variants_in(html: &str) -> Vec<(i64, String)> {
    html.split("/img/")
        .skip(1)
        .filter_map(|rest| {
            let address: String = rest
                .chars()
                .take_while(|character| character.is_ascii_alphanumeric() || "/._-".contains(*character))
                .collect();
            let mut parts = address.splitn(3, '/');
            let asset: i64 = parts.next()?.parse().ok()?;
            let signature = parts.next()?;
            let name = parts.next()?;
            let variant = Variant::parse(name)?;

            (is_signed(asset, name, signature) && variant.width.or(variant.height)? <= LARGEST_WARMED)
                .then(|| (asset, name.to_owned()))
        })
        .collect()
}

/// Hands the copies that aren't kept yet to the queue, one job per picture, and says for how
/// many pictures.
pub async fn warm(variants: BTreeSet<(i64, String)>) -> laravel::Result<usize> {
    // One listing instead of a question per copy: in a bucket, each question is a request of its own.
    let kept: HashSet<String> = storage::disk(DISK)?.all_files(FOLDER).try_collect().await?;
    let mut missing: BTreeMap<i64, Vec<String>> = BTreeMap::new();

    for (asset, name) in variants {
        if !kept.contains(&format!("{}/{name}", folder(asset))) {
            missing.entry(asset).or_default().push(name);
        }
    }

    if missing.is_empty() {
        return Ok(0);
    }

    let pictures = missing.len();
    let jobs = missing
        .into_iter()
        .map(|(asset_id, names)| WarmPicture { asset_id, names });
    // One picture that can't be read mustn't keep the others from being made.
    let batch = queue::batch(jobs).name("Warm pictures").allow_failures().await?;

    cache::put(WARMING, batch, 3650.days()).await?;

    Ok(pictures)
}

/// How the last picture warming went, or how far it has got.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Warming {
    /// The pictures whose copies are made, or failed.
    pub done: u64,
    pub failed: u64,
    pub total: u64,
    /// When it was started and when it finished, in seconds since 1970.
    pub since: i64,
    pub finished: Option<i64>,
    /// Stopped by a newer warming, which makes the copies still missing.
    pub cancelled: bool,
}

/// Stops a picture warming that hasn't finished, so a new warming doesn't wait in the queue
/// behind the copies of the last one. Workers skip the jobs left over.
pub async fn cancel_warming() -> laravel::Result<()> {
    let Some(id) = cache::get::<BatchId>(WARMING).await? else {
        return Ok(());
    };

    if let Some(batch) = queue::find_batch(id).await?
        && !batch.is_finished()
        && !batch.is_cancelled()
    {
        queue::cancel_batch(id).await?;
    }

    Ok(())
}

/// The last picture warming, if there was one.
pub async fn warming() -> laravel::Result<Option<Warming>> {
    let Some(id) = cache::get::<BatchId>(WARMING).await? else {
        return Ok(None);
    };

    Ok(queue::find_batch(id).await?.map(|batch| Warming {
        done: batch.processed_jobs() + batch.failed_jobs(),
        failed: batch.failed_jobs(),
        total: batch.total_jobs(),
        since: batch.created_at().as_second(),
        finished: batch.finished_at().or(batch.cancelled_at()).map(|at| at.as_second()),
        cancelled: batch.is_cancelled(),
    }))
}

/// The smaller copies of pictures kept on [`DISK`].
#[derive(Clone, Debug, serde::Serialize)]
pub struct Kept {
    pub variants: usize,
    pub pictures: usize,
}

/// Counts the smaller copies kept so far, and the pictures they were made from.
pub async fn kept() -> laravel::Result<Kept> {
    let files: Vec<String> = laravel::storage::disk(DISK)?.all_files(FOLDER).try_collect().await?;
    let pictures: HashSet<&str> = files
        .iter()
        .filter_map(|file| file.strip_prefix(FOLDER)?.trim_start_matches('/').split('/').next())
        .collect();

    Ok(Kept {
        variants: files.len(),
        pictures: pictures.len(),
    })
}

const FOLDER: &str = "asset-variants";

/// Where the variants of an asset are kept on [`DISK`].
pub fn folder(asset: i64) -> String {
    format!("{FOLDER}/{asset}")
}

fn signature(asset: i64, name: &str) -> laravel::Result<String> {
    sign(&format!("{asset}/{name}"))
}

/// Signs a text with the application's key, so that an address holding it can't be made up.
pub fn sign(text: &str) -> laravel::Result<String> {
    let key = laravel::config()
        .app
        .key
        .clone()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| laravel::Error::msg("signed addresses need `APP_KEY` to be set"))?;

    let mut mac =
        Hmac::<Sha256>::new_from_slice(key.as_bytes()).map_err(|error| laravel::Error::msg(error.to_string()))?;

    mac.update(text.as_bytes());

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
    fn a_webp_copy_gives_up_detail_for_size() {
        // Noise is the worst case for a file's size, and what a photo is closest to.
        let noise = image::RgbImage::from_fn(200, 100, |x, y| {
            image::Rgb([(x * 37 + y * 91) as u8, ((x * 53) ^ (y * 17)) as u8, (x * y) as u8])
        });
        let mut picture = Cursor::new(Vec::new());

        DynamicImage::ImageRgb8(noise)
            .write_to(&mut picture, ImageFormat::Png)
            .unwrap();

        let mut variant = Variant::new(Format::Webp);
        variant.width = Some(100);

        let fine = variant.render(picture.get_ref()).unwrap();

        variant.quality = 10;

        let rough = variant.render(picture.get_ref()).unwrap();

        assert_eq!(dimensions(&fine), Some((100, 50)));
        assert!(rough.len() < fine.len());
    }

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
