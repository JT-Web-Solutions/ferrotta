use laravel::prelude::*;

use super::assets::Shown;
use crate::models::Asset;

const LIMIT: u64 = 48;

#[laravel::query]
pub struct Wanted {
    /// Text to look for in names.
    search: Option<String>,
}

/// The pictures an image field can choose from, newest first.
pub async fn index(Query(wanted): Query<Wanted>) -> laravel::Result<Json<Vec<Shown>>> {
    let mut assets = Asset::query().filter(Asset::mime.like("image/%"));

    if let Some(search) = wanted
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty())
    {
        assets = assets.filter(Asset::name.contains(search));
    }

    let assets = assets
        .order_by(Asset::created_at.desc())
        .order_by(Asset::id.desc())
        .limit(LIMIT)
        .get()
        .await?;

    let mut options = Vec::with_capacity(assets.len());

    for asset in assets {
        options.push(Shown::of(asset).await?);
    }

    Ok(Json(options))
}
