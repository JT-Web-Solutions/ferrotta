use laravel::db::col;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::content::Collection;
use crate::locale;
use crate::models::{Asset, Entry};

const PER_PAGE: u64 = 24;
const MAX_LENGTH: usize = 255;

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAsset {
    #[validate(
        required.message("validation.required"),
        mimes("jpg", "png", "gif", "bmp", "webp", "pdf").message("validation.asset_type"),
        max_kilobytes(20480).message("validation.asset_too_large")
    )]
    file: UploadedFile,
}

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveAsset {
    name: Option<String>,
    alt: Option<String>,
}

/// An asset as the admin shows it.
#[derive(Serialize)]
pub struct Shown {
    id: i64,
    name: String,
    path: String,
    url: String,
    mime: String,
    size: i64,
    image: bool,
    alt: String,
    created_at: Timestamp,
}

impl Shown {
    pub async fn of(asset: Asset) -> laravel::Result<Self> {
        Ok(Self {
            url: asset.url().await?,
            image: asset.is_image(),
            id: asset.id,
            name: asset.name,
            path: asset.path,
            mime: asset.mime,
            size: asset.size,
            alt: asset.alt.unwrap_or_default(),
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

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty());

    let mut assets = Asset::query();

    if let Some(search) = search {
        assets = assets.filter(Asset::name.contains(search));
    }

    let page = assets
        .order_by(Asset::created_at.desc())
        .order_by(Asset::id.desc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters);

    let mut shown = Vec::with_capacity(page.items().len());

    for asset in page.items() {
        shown.push(Shown::of(asset.clone()).await?);
    }

    let mut shown = shown.into_iter();
    let assets = page.map(|_| shown.next());

    Ok(inertia::render(
        "Admin/Assets/Index",
        props! { assets => assets, search => search },
    ))
}

/// Stores one uploaded file. The assets page sends each chosen file on its own.
pub async fn store(Valid(form): Valid<StoreAsset>) -> laravel::Result<Json<Shown>> {
    Ok(Json(Shown::of(Asset::keep(&form.file).await?).await?))
}

pub async fn edit(Params(asset): Params<i64>, request: Request) -> laravel::Result<Page> {
    let asset = Asset::find(asset).await?.or_abort(404)?;
    let locale = locale::resolve(&request);
    let collections = Collection::all().await?;

    let entries: Vec<Usage> = used_by(&asset)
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

    Ok(inertia::render(
        "Admin/Assets/Edit",
        props! { asset => Shown::of(asset).await?, entries => entries },
    ))
}

pub async fn update(Params(asset): Params<i64>, form: Valid<SaveAsset>) -> laravel::Result<Redirect> {
    let mut asset = Asset::find(asset).await?.or_abort(404)?;
    let mut errors = InvalidInput::new();
    let name = form.name.as_deref().map(str::trim).unwrap_or_default();
    let alt = form.alt.as_deref().map(str::trim).filter(|alt| !alt.is_empty());

    if name.is_empty() {
        errors.add("name", "validation.required");
    } else if name.chars().count() > MAX_LENGTH {
        errors.add("name", "validation.too_long");
    }

    if alt.is_some_and(|alt| alt.chars().count() > MAX_LENGTH) {
        errors.add("alt", "validation.too_long");
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    asset.update().name(name).alt(alt.map(str::to_owned)).await?;

    Ok(Redirect::back().with("status", "assets.updated"))
}

pub async fn destroy(Params(asset): Params<i64>) -> laravel::Result<Redirect> {
    Asset::find(asset).await?.or_abort(404)?.remove().await?;

    Ok(redirect!(index).with("status", "assets.deleted"))
}

/// The entries whose fields hold the asset.
async fn used_by(asset: &Asset) -> laravel::Result<Vec<Entry>> {
    // An entry stores an image by its path, which is unique enough to look for in the stored values.
    let entries = Entry::query()
        .filter(col("data").contains(&asset.path))
        .order_by(Entry::title)
        .get()
        .await?;

    Ok(entries)
}
