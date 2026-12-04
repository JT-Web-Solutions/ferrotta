use laravel::db::Json;
use laravel::http::UploadedFile;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::storage;
use laravel::time::Timestamp;

use crate::assets::{Container, MAIN};
use crate::content::UPLOADS;
use crate::images::{self, Format, Variant};
use crate::svg;

/// The types of files the library takes, as their contents say, besides SVG pictures.
const TYPES: [&str; 9] = [
    "image/jpeg",
    "image/png",
    "image/gif",
    "image/bmp",
    "image/webp",
    "application/pdf",
    "video/mp4",
    "video/webm",
    "video/quicktime",
];

const SVG: &str = "image/svg+xml";

/// A file an editor uploaded, such as a picture, a video, or a PDF.
#[model]
pub struct Asset {
    pub id: i64,
    /// The handle of the container in `content/assets` that holds the file.
    #[default]
    pub container: String,
    /// The folder the file is sorted into, such as `team/2026`. Empty at the container's root.
    #[default]
    pub folder: String,
    /// The file's place on the container's disk.
    pub path: String,
    /// The name editors see and search for. It starts out as the uploaded file's name.
    pub name: String,
    pub mime: String,
    /// The file's size in bytes.
    pub size: i64,
    /// What a picture shows, for visitors who can't see it.
    pub alt: Option<String>,
    #[default]
    pub tags: Json<Vec<String>>,
    /// A picture's size in pixels. Unknown for an SVG, which has none.
    pub width: Option<i32>,
    pub height: Option<i32>,
    /// The point that stays in view when the picture is cropped, in percent from the top left.
    /// Without one, that's the picture's middle.
    pub focus_x: Option<i32>,
    pub focus_y: Option<i32>,
    /// The part of the picture that's shown, in its own pixels. Without one, that's all of it.
    pub crop_x: Option<i32>,
    pub crop_y: Option<i32>,
    pub crop_width: Option<i32>,
    pub crop_height: Option<i32>,
    /// How often the file was replaced by another one.
    #[default]
    pub version: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An uploaded file the library takes, ready to be stored.
pub enum Accepted {
    /// A file whose contents name its type.
    Typed(&'static str),
    /// An SVG picture, already cleaned of everything that could run.
    Svg(Vec<u8>),
}

impl Accepted {
    /// Looks at an uploaded file's contents. Answers nothing for a type the library doesn't take.
    pub async fn of(file: &UploadedFile) -> laravel::Result<Option<Self>> {
        if let Some(known) = TYPES.iter().find(|known| file.content_type() == Some(**known)) {
            return Ok(Some(Self::Typed(known)));
        }

        // An SVG is text, so only its name hints at it; cleaning tells whether it really is one.
        if file.client_name().to_lowercase().ends_with(".svg") {
            return Ok(svg::clean(&file.bytes().await?).map(Self::Svg));
        }

        Ok(None)
    }

    pub fn is_image(&self) -> bool {
        self.mime().starts_with("image/")
    }

    pub fn mime(&self) -> &'static str {
        match self {
            Self::Typed(mime) => mime,
            Self::Svg(_) => SVG,
        }
    }
}

impl Asset {
    /// Stores an accepted upload in a container's folder and remembers it.
    pub async fn keep(
        container: &Container,
        folder: &str,
        file: &UploadedFile,
        accepted: Accepted,
    ) -> laravel::Result<Self> {
        let (path, mime, size, dimensions) = match accepted {
            Accepted::Typed(mime) => {
                let dimensions = if mime.starts_with("image/") {
                    images::dimensions(&file.bytes().await?)
                } else {
                    None
                };
                let path = file.store(&container.path).disk(&container.disk).await?;

                (path, mime, file.size(), dimensions)
            }
            Accepted::Svg(picture) => {
                let path = format!("{}/{}.svg", container.path, laravel::str::random(40));
                let size = picture.len() as u64;

                storage::disk(&container.disk)?.put(&path, picture).await?;

                (path, SVG, size, None)
            }
        };
        let side = |side: u32| i32::try_from(side).ok();

        let name: String = file.client_name().trim().chars().take(255).collect();

        Self::create()
            .container(&container.handle)
            .folder(folder)
            .path(&path)
            .name(if name.is_empty() { path.as_str() } else { name.as_str() })
            .mime(mime)
            .size(i64::try_from(size).unwrap_or(i64::MAX))
            .width(dimensions.and_then(|(width, _)| side(width)))
            .height(dimensions.and_then(|(_, height)| side(height)))
            .await
    }

    /// The point that stays in view when the picture is cropped, in percent from the top left.
    pub fn focus(&self) -> (u8, u8) {
        let percent = |stored: Option<i32>| {
            stored
                .and_then(|percent| u8::try_from(percent).ok())
                .unwrap_or(50)
                .min(100)
        };

        (percent(self.focus_x), percent(self.focus_y))
    }

    /// The part of the picture that's shown, as its left and top edge and its width and height in
    /// the picture's own pixels. Nothing while the whole picture is shown.
    pub fn crop(&self) -> Option<[u32; 4]> {
        let side = |stored: Option<i32>| stored.and_then(|side| u32::try_from(side).ok());
        let (width, height) = (side(self.width)?, side(self.height)?);
        let [left, top, crop_width, crop_height] = [
            side(self.crop_x)?,
            side(self.crop_y)?,
            side(self.crop_width)?,
            side(self.crop_height)?,
        ];

        (crop_width > 0 && crop_height > 0 && left + crop_width <= width && top + crop_height <= height).then_some([
            left,
            top,
            crop_width,
            crop_height,
        ])
    }

    /// The size of what's shown of the picture, in pixels.
    pub fn shown_size(&self) -> Option<(u32, u32)> {
        match self.crop() {
            Some([_, _, width, height]) => Some((width, height)),
            None => Some((u32::try_from(self.width?).ok()?, u32::try_from(self.height?).ok()?)),
        }
    }

    /// The focal point in percent from the top left of what's shown of the picture. A point
    /// outside the crop moves to the crop's nearest edge.
    pub fn shown_focus(&self) -> (u8, u8) {
        let (x, y) = self.focus();
        let (Some([left, top, crop_width, crop_height]), Some(width), Some(height)) =
            (self.crop(), self.width, self.height)
        else {
            return (x, y);
        };
        let within = |percent: u8, full: i32, start: u32, part: u32| {
            let point = f64::from(full) * f64::from(percent) / 100.0;
            let moved = (point - f64::from(start)) / f64::from(part) * 100.0;

            // Rounded and held between 0 and 100, so it fits.
            moved.round().clamp(0.0, 100.0) as u8
        };

        (within(x, width, left, crop_width), within(y, height, top, crop_height))
    }

    /// A variant of the picture to start from, if variants can be made of this file.
    pub fn variant(&self) -> Option<Variant> {
        let mut variant = Variant::new(Format::of(&self.mime)?);

        variant.crop = self.crop();
        variant.focus = self.shown_focus();
        variant.version = u32::try_from(self.version).unwrap_or(0);

        Some(variant)
    }

    /// Learns the size of a picture that was stored before sizes were kept, so that it can be
    /// cropped. Answers whether the picture could be measured.
    pub async fn measure(&mut self, containers: &[Container]) -> laravel::Result<bool> {
        // Reading the file is only worth it for pictures variants can be made of.
        const UP_TO: u64 = 256 * 1024 * 1024;

        let container = containers.iter().find(|container| container.handle == self.container);
        let (Some(container), true) = (container, self.width.is_none() && self.is_image()) else {
            return Ok(false);
        };
        let Ok(picture) = storage::disk(&container.disk)?.get_with_limit(&self.path, UP_TO).await else {
            return Ok(false);
        };
        let Some((width, height)) = images::dimensions(&picture) else {
            return Ok(false);
        };
        let (Ok(width), Ok(height)) = (i32::try_from(width), i32::try_from(height)) else {
            return Ok(false);
        };

        self.update().width(Some(width)).height(Some(height)).await?;

        Ok(true)
    }

    /// Forgets the variants made so far, such as after the focal point moved.
    pub async fn forget_variants(&self) -> laravel::Result<()> {
        storage::disk(images::DISK)?
            .delete_directory(&images::folder(self.id))
            .await
    }

    pub fn is_image(&self) -> bool {
        self.mime.starts_with("image/")
    }

    pub fn is_video(&self) -> bool {
        self.mime.starts_with("video/")
    }

    /// The address the file is served at, which depends on the disk its container lives on.
    /// A file of a private container has none.
    pub async fn url(&self, containers: &[Container]) -> laravel::Result<Option<String>> {
        let Some(container) = containers
            .iter()
            .find(|container| container.handle == self.container && !container.private)
        else {
            return Ok(None);
        };

        Ok(Some(storage::disk(&container.disk)?.url(&self.path).await?))
    }

    /// Puts another file of the same type in the place of this one. The file keeps its address,
    /// and what was set for the old picture's shape is forgotten.
    pub async fn replace(
        &mut self,
        container: &Container,
        file: &UploadedFile,
        accepted: Accepted,
    ) -> laravel::Result<()> {
        let contents = match accepted {
            Accepted::Typed(_) => file.bytes().await?,
            Accepted::Svg(picture) => picture,
        };
        let dimensions = if self.is_image() {
            images::dimensions(&contents)
        } else {
            None
        };
        let side = |side: u32| i32::try_from(side).ok();
        let size = i64::try_from(contents.len()).unwrap_or(i64::MAX);
        let version = self.version.saturating_add(1);

        storage::disk(&container.disk)?.put(&self.path, contents).await?;

        self.update()
            .size(size)
            .width(dimensions.and_then(|(width, _)| side(width)))
            .height(dimensions.and_then(|(_, height)| side(height)))
            .crop_x(None::<i32>)
            .crop_y(None::<i32>)
            .crop_width(None::<i32>)
            .crop_height(None::<i32>)
            .focus_x(None::<i32>)
            .focus_y(None::<i32>)
            .version(version)
            .await?;

        self.forget_variants().await
    }

    /// Removes the file from its disk and forgets it.
    pub async fn remove(self, containers: &[Container]) -> laravel::Result<()> {
        if let Some(container) = containers.iter().find(|container| container.handle == self.container) {
            storage::disk(&container.disk)?.delete(&self.path).await?;
        }

        self.forget_variants().await?;
        self.delete().await
    }
}

#[factory(Asset)]
pub struct AssetFactory;

impl AssetFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Asset> {
        let name = fake.unique().slug();

        create!(Asset {
            container: MAIN,
            path: format!("{UPLOADS}/{name}.png"),
            name: format!("{name}.png"),
            mime: "image/png",
            size: 1024,
        })
    }
}
