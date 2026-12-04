use std::collections::BTreeSet;

use laravel::db::Json as Stored;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use crate::assets::{self, Container, MAIN};
use crate::config::services::{Ai, Assets};
use crate::content::{Collection, Field, FieldType};
use crate::locale;
use crate::models::{Accepted, Asset, AssetFolder, Entry};
use crate::richtext;

const PER_PAGE: u64 = 24;
const MAX_LENGTH: usize = 255;
const MAX_TAGS: usize = 20;
const MAX_TAG_LENGTH: usize = 40;
/// The width of the small copies the lists show, in pixels.
const THUMBNAIL: u32 = 480;

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    container: Option<String>,
    folder: Option<String>,
    search: Option<String>,
    tag: Option<String>,
    /// `missing` lists the pictures nobody has described yet.
    alt: Option<String>,
}

const MISSING: &str = "missing";

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAsset {
    #[validate(required.message("validation.required"))]
    file: UploadedFile,
    container: Option<String>,
    folder: Option<String>,
    /// `image` when the upload comes from an image field, which takes nothing else.
    only: Option<String>,
}

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveAsset {
    name: Option<String>,
    alt: Option<String>,
    folder: Option<String>,
    tags: Option<Vec<String>>,
    /// The focal point in percent from the top left. A form sends numbers as text.
    focus_x: Option<String>,
    focus_y: Option<String>,
    /// The part of the picture to show, as `left,top,width,height` in its own pixels. The whole
    /// picture removes the crop; a form that doesn't send one leaves the crop as it is.
    crop: Option<String>,
}

/// An asset as the admin shows it.
#[derive(Serialize)]
pub struct Shown {
    id: i64,
    name: String,
    container: String,
    folder: String,
    /// Nothing while the asset's container is missing.
    url: Option<String>,
    /// Whether the file is kept away from visitors, so that its address works in the admin only.
    private: bool,
    /// A small copy for lists. Nothing for a file no variant can be made of.
    thumbnail: Option<String>,
    width: Option<i32>,
    height: Option<i32>,
    focus_x: u8,
    focus_y: u8,
    /// The part that's shown, as its left and top edge, width, and height in the picture's pixels.
    crop: Option<[u32; 4]>,
    /// Whether the picture can be cropped and resized.
    croppable: bool,
    mime: String,
    size: i64,
    image: bool,
    video: bool,
    alt: String,
    tags: Vec<String>,
    created_at: Timestamp,
}

impl Shown {
    pub async fn of(asset: Asset, containers: &[Container]) -> laravel::Result<Self> {
        let thumbnail = match asset.variant() {
            Some(mut variant) => {
                variant.width = Some(THUMBNAIL);

                Some(variant.url(asset.id)?)
            }
            None => None,
        };

        let private = containers
            .iter()
            .any(|container| container.handle == asset.container && container.private);

        Ok(Self {
            url: match private {
                true => Some(format!("/admin/assets/{}/file", asset.id)),
                false => asset.url(containers).await?,
            },
            private,
            crop: asset.crop(),
            croppable: thumbnail.is_some() && asset.width.is_some(),
            thumbnail,
            width: asset.width,
            height: asset.height,
            focus_x: asset.focus().0,
            focus_y: asset.focus().1,
            image: asset.is_image(),
            video: asset.is_video(),
            id: asset.id,
            name: asset.name,
            container: asset.container,
            folder: asset.folder,
            mime: asset.mime,
            size: asset.size,
            alt: asset.alt.unwrap_or_default(),
            tags: asset.tags.0,
            created_at: asset.created_at,
        })
    }
}

/// An entry that shows an asset.
#[derive(Serialize)]
struct Usage {
    id: i64,
    title: String,
    collection: String,
    collection_title: String,
}

pub async fn index(Query(filters): Query<Filters>, request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let containers = Container::all().await?;
    let handle = filters.container.as_deref().unwrap_or(MAIN);
    let container = containers
        .iter()
        .find(|container| container.handle == handle)
        .or_abort(404)?;

    let filled = |text: &Option<String>| {
        text.as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let folder = filled(&filters.folder).unwrap_or_default();
    let search = filled(&filters.search);
    let tag = filled(&filters.tag);
    let undescribed = filters.alt.as_deref() == Some(MISSING);
    // A picture without a description says nothing to people who can't see it, or to search engines.
    let lacks_alt = || Asset::mime.starts_with("image/") & (Asset::alt.is_null() | Asset::alt.eq(""));

    let known = folders_of(&container.handle).await?;

    if !folder.is_empty() && !known.iter().any(|other| other.path == folder) {
        laravel::abort!(404);
    }

    let mut assets = Asset::query().filter(Asset::container.eq(&container.handle));

    // A search, a tag, or the pictures without a description are looked for in the whole
    // container; otherwise the list is one folder.
    if search.is_none() && tag.is_none() && !undescribed {
        assets = assets.filter(Asset::folder.eq(&folder));
    }

    if undescribed {
        assets = assets.filter(lacks_alt());
    }

    if let Some(search) = &search {
        assets = assets.filter(Asset::name.contains(search));
    }

    if let Some(tag) = &tag {
        assets = assets.filter(Asset::tags.json_contains(tag.as_str()));
    }

    let page = assets
        .order_by(Asset::created_at.desc())
        .order_by(Asset::id.desc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters);

    let mut shown = Vec::with_capacity(page.items().len());

    for asset in page.items() {
        shown.push(Shown::of(asset.clone(), &containers).await?);
    }

    let mut shown = shown.into_iter();
    let assets = page.map(|_| shown.next());

    let below: Vec<Value> = known
        .iter()
        .filter(|other| other.parent() == folder)
        .map(|other| json!({ "id": other.id, "name": other.name(), "path": other.path }))
        .collect();

    let current = known.iter().find(|other| other.path == folder).map(|folder| folder.id);

    Ok(inertia::render(
        "Admin/Assets/Index",
        props! {
            assets => assets,
            containers => described(&containers, locale),
            container => container.handle.clone(),
            folder => json!({ "id": current, "path": folder }),
            folders => below,
            all_folders => known.iter().map(|folder| folder.path.clone()).collect::<Vec<_>>(),
            tags => tags_of(&container.handle).await?,
            search => search,
            tag => tag,
            undescribed => json!({
                "showing": undescribed,
                "count": Asset::query()
                    .filter(Asset::container.eq(&container.handle))
                    .filter(lacks_alt())
                    .count()
                    .await?,
            }),
        },
    ))
}

/// Stores one uploaded file. The assets page sends each chosen file on its own.
pub async fn store(Valid(form): Valid<StoreAsset>) -> laravel::Result<Json<Shown>> {
    let containers = Container::all().await?;
    let handle = form.container.as_deref().unwrap_or(MAIN);
    let container = containers
        .iter()
        .find(|container| container.handle == handle)
        .or_abort(404)?;
    let folder = form.folder.as_deref().map(str::trim).unwrap_or_default();
    let limit = laravel::config().section::<Assets>().max_upload_mb;
    let mut errors = InvalidInput::new();

    if !folder.is_empty() && !folder_exists(&container.handle, folder).await? {
        errors.add("folder", "validation.folder_missing");
    }

    let accepted = if form.file.size() > limit * 1024 * 1024 {
        errors.add("file", "validation.asset_too_large");

        None
    } else {
        match Accepted::of(&form.file).await? {
            Some(accepted) if form.only.as_deref() == Some("image") && !accepted.is_image() => {
                errors.add("file", "validation.image");

                None
            }
            None => {
                errors.add("file", "validation.asset_type");

                None
            }
            accepted => accepted,
        }
    };

    let Some(accepted) = accepted.filter(|_| errors.is_empty()) else {
        return Err(errors.into());
    };

    let asset = Asset::keep(container, folder, &form.file, accepted).await?;

    Ok(Json(Shown::of(asset, &containers).await?))
}

pub async fn edit(Params(asset): Params<i64>, request: Request) -> laravel::Result<Page> {
    let mut asset = Asset::find(asset).await?.or_abort(404)?;
    let locale = locale::resolve(&request);
    let containers = Container::all().await?;

    // A picture from before sizes were kept is measured now, so it can be cropped like any other.
    asset.measure(&containers).await?;

    let collections = Collection::all().await?;

    let entries: Vec<Usage> = used_by(&collections, asset.id)
        .await?
        .into_iter()
        .map(|entry| Usage {
            id: entry.id,
            title: entry.title,
            collection_title: collections
                .iter()
                .find(|collection| collection.handle == entry.collection)
                .map(|collection| collection.title.in_locale(locale))
                .unwrap_or_else(|| entry.collection.clone()),
            collection: entry.collection,
        })
        .collect();

    let folders: Vec<String> = folders_of(&asset.container)
        .await?
        .into_iter()
        .map(|folder| folder.path)
        .collect();

    Ok(inertia::render(
        "Admin/Assets/Edit",
        props! {
            tags => tags_of(&asset.container).await?,
            // Whether an AI service is set up that can suggest a description of this picture.
            suggestions => laravel::config().section::<Ai>().is_set_up() && asset.variant().is_some(),
            folders => folders,
            containers => described(&containers, locale),
            // A link to a private file that can be passed on, and the days it works for.
            shared => match containers.iter().any(|container| container.handle == asset.container && container.private) {
                true => Some(json!({ "url": assets::shared_url(asset.id)?, "days": assets::SHARED_FOR_DAYS })),
                false => None,
            },
            asset => Shown::of(asset, &containers).await?,
            entries => entries,
        },
    ))
}

pub async fn update(Params(asset): Params<i64>, form: Valid<SaveAsset>) -> laravel::Result<Redirect> {
    let mut asset = Asset::find(asset).await?.or_abort(404)?;
    let mut errors = InvalidInput::new();
    let name = form.name.as_deref().map(str::trim).unwrap_or_default();
    let alt = form.alt.as_deref().map(str::trim).filter(|alt| !alt.is_empty());
    let folder = form.folder.as_deref().map(str::trim).unwrap_or_default();

    if name.is_empty() {
        errors.add("name", "validation.required");
    } else if name.chars().count() > MAX_LENGTH {
        errors.add("name", "validation.too_long");
    }

    if alt.is_some_and(|alt| alt.chars().count() > MAX_LENGTH) {
        errors.add("alt", "validation.too_long");
    }

    if !folder.is_empty() && !folder_exists(&asset.container, folder).await? {
        errors.add("folder", "validation.folder_missing");
    }

    // Tags are compared without regard to case, and each is kept once, as first written.
    let mut seen = BTreeSet::new();
    let tags: Vec<String> = form
        .tags
        .iter()
        .flatten()
        .map(|tag| tag.trim().to_owned())
        .filter(|tag| !tag.is_empty() && seen.insert(tag.to_lowercase()))
        .collect();

    if tags.len() > MAX_TAGS || tags.iter().any(|tag| tag.chars().count() > MAX_TAG_LENGTH) {
        errors.add("tags", "validation.tags");
    }

    // A form that doesn't send a focal point leaves it as it is.
    let percent = |text: &Option<String>| match text.as_deref().map(str::trim).filter(|text| !text.is_empty()) {
        None => Ok(None),
        Some(text) => text
            .parse::<i32>()
            .ok()
            .filter(|percent| (0..=100).contains(percent))
            .map(Some)
            .ok_or(()),
    };
    let focus = match (percent(&form.focus_x), percent(&form.focus_y)) {
        (Ok(x), Ok(y)) => x.zip(y),
        _ => {
            errors.add("focus", "validation.invalid");

            None
        }
    };

    let crop = match form.crop.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(text) => match wanted_crop(&asset, text) {
            Some(crop) => Some(crop),
            None => {
                errors.add("crop", "validation.invalid");

                None
            }
        },
    };

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let stored = [asset.crop_x, asset.crop_y, asset.crop_width, asset.crop_height];
    let moved = focus.is_some_and(|(x, y)| (x, y) != (i32::from(asset.focus().0), i32::from(asset.focus().1)))
        || crop.is_some_and(|crop| crop.map_or([None; 4], |sides| sides.map(Some)) != stored);

    let mut update = asset
        .update()
        .name(name)
        .alt(alt.map(str::to_owned))
        .folder(folder)
        .tags(Stored(tags));

    if let Some((x, y)) = focus {
        update = update.focus_x(Some(x)).focus_y(Some(y));
    }

    if let Some(crop) = crop {
        let side = |index: usize| crop.map(|sides| sides[index]);

        update = update
            .crop_x(side(0))
            .crop_y(side(1))
            .crop_width(side(2))
            .crop_height(side(3));
    }

    update.await?;

    // Variants cropped around the old point are of no use anymore.
    if moved {
        asset.forget_variants().await?;
    }

    Ok(Redirect::back().with("status", "assets.updated"))
}

pub async fn destroy(Params(asset): Params<i64>) -> laravel::Result<Redirect> {
    let asset = Asset::find(asset).await?.or_abort(404)?;
    let back = list_url(&asset.container, &asset.folder);

    asset.remove(&Container::all().await?).await?;

    Ok(Redirect::to(back).with("status", "assets.deleted"))
}

/// Reads the crop a form asks for. Answers nothing when it isn't a part of the picture, and no
/// crop when it is the whole picture.
fn wanted_crop(asset: &Asset, text: &str) -> Option<Option<[i32; 4]>> {
    let (width, height) = (asset.width?, asset.height?);

    asset.variant()?;

    let sides: Vec<i32> = text
        .split(',')
        .map(|side| side.trim().parse().ok())
        .collect::<Option<_>>()?;
    let [left, top, crop_width, crop_height]: [i32; 4] = sides.try_into().ok()?;
    let fits = left >= 0
        && top >= 0
        && crop_width > 0
        && crop_height > 0
        && left.checked_add(crop_width)? <= width
        && top.checked_add(crop_height)? <= height;
    let crop = [left, top, crop_width, crop_height];

    fits.then(|| (crop != [0, 0, width, height]).then_some(crop))
}

/// The address of the list that shows a folder of a container.
pub fn list_url(container: &str, folder: &str) -> String {
    let encode = |text: &str| -> String {
        text.bytes()
            .map(|byte| match byte {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
                other => format!("%{other:02X}"),
            })
            .collect()
    };

    if folder.is_empty() {
        format!("/admin/assets?container={}", encode(container))
    } else {
        format!(
            "/admin/assets?container={}&folder={}",
            encode(container),
            encode(folder)
        )
    }
}

/// The containers as the admin lists them.
pub fn described(containers: &[Container], locale: &str) -> Vec<Value> {
    containers
        .iter()
        .map(|container| {
            json!({
                "handle": container.handle,
                "title": container.title.in_locale(locale),
                "disk": container.disk,
                "private": container.private,
            })
        })
        .collect()
}

/// A container's folders, ordered by path so that each comes after the one it's in.
pub async fn folders_of(container: &str) -> laravel::Result<Vec<AssetFolder>> {
    AssetFolder::query()
        .filter(AssetFolder::container.eq(container))
        .order_by(AssetFolder::path)
        .get()
        .await
}

pub(super) async fn folder_exists(container: &str, path: &str) -> laravel::Result<bool> {
    if !path.split('/').all(assets::is_name) {
        return Ok(false);
    }

    AssetFolder::query()
        .filter(AssetFolder::container.eq(container))
        .filter(AssetFolder::path.eq(path))
        .exists()
        .await
}

/// Every tag used in a container, in alphabetical order.
async fn tags_of(container: &str) -> laravel::Result<Vec<String>> {
    let assets = Asset::query()
        .filter(Asset::container.eq(container))
        .filter(Asset::tags.json_length().gt(0))
        .get()
        .await?;

    let mut tags: Vec<String> = assets.into_iter().flat_map(|asset| asset.tags.0).collect();

    tags.sort_by_key(|tag| tag.to_lowercase());
    tags.dedup_by_key(|tag| tag.to_lowercase());

    Ok(tags)
}

/// The entries that hold the asset in a field or show it in a text.
pub async fn used_by(collections: &[Collection], asset: i64) -> laravel::Result<Vec<Entry>> {
    let mut using = Vec::new();

    for collection in collections {
        let fields: Vec<&Field> = collection.all_fields().collect();

        if !has_images(&fields) {
            continue;
        }

        let entries = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .order_by(Entry::title)
            .get()
            .await?;

        using.extend(entries.into_iter().filter(|entry| shows(&fields, &entry.data, asset)));
    }

    Ok(using)
}

fn has_images(fields: &[&Field]) -> bool {
    fields.iter().any(|field| match field.kind {
        FieldType::Image | FieldType::Images | FieldType::Files | FieldType::Richtext => true,
        FieldType::Group | FieldType::Blocks => has_images(&field.inner_fields().collect::<Vec<_>>()),
        _ => false,
    })
}

fn shows(fields: &[&Field], data: &Value, asset: i64) -> bool {
    fields.iter().any(|field| {
        let stored = &data[&field.handle];

        match field.kind {
            FieldType::Image => stored.as_i64() == Some(asset),
            FieldType::Images | FieldType::Files => stored
                .as_array()
                .is_some_and(|ids| ids.iter().any(|id| id.as_i64() == Some(asset))),
            FieldType::Richtext => stored
                .as_str()
                .is_some_and(|text| richtext::asset_ids(text).any(|id| id == asset)),
            FieldType::Group => {
                let fields: Vec<&Field> = field.fields.iter().collect();

                stored
                    .as_array()
                    .is_some_and(|rows| rows.iter().any(|row| shows(&fields, row, asset)))
            }
            FieldType::Blocks => stored.as_array().is_some_and(|blocks| {
                blocks.iter().any(|block| {
                    let set = block.as_object().and_then(|block| field.set_of(block));
                    let fields: Vec<&Field> = set.iter().flat_map(|set| set.fields.iter()).collect();

                    shows(&fields, block, asset)
                })
            }),
            _ => false,
        }
    })
}
