use laravel::prelude::*;

use super::assets::Shown;
use crate::assets::Container;
use crate::models::Asset;

const LIMIT: u64 = 48;

#[laravel::query]
pub struct Wanted {
    /// Text to look for in names.
    search: Option<String>,
    /// The container to look in. Without one, every container is searched.
    container: Option<String>,
    /// Comma-separated ids to look up instead, such as the picture a field already holds.
    ids: Option<String>,
    /// Set to `any` by a field that takes every kind of file. Otherwise only pictures are offered.
    kind: Option<String>,
}

/// The files a field can choose from, newest first: pictures, unless every kind is asked for.
pub async fn index(Query(wanted): Query<Wanted>) -> laravel::Result<Json<Vec<Shown>>> {
    let containers = Container::all().await?;
    let mut assets = Asset::query();

    if let Some(ids) = &wanted.ids {
        let ids: Vec<i64> = ids.split(',').filter_map(|id| id.trim().parse().ok()).collect();

        assets = assets.filter(Asset::id.is_in(ids));
    } else {
        if wanted.kind.as_deref() != Some("any") {
            assets = assets.filter(Asset::mime.like("image/%"));
        }

        if let Some(container) = wanted.container.as_deref().filter(|container| !container.is_empty()) {
            assets = assets.filter(Asset::container.eq(container));
        }

        if let Some(search) = wanted
            .search
            .as_deref()
            .map(str::trim)
            .filter(|search| !search.is_empty())
        {
            assets = assets.filter(Asset::name.contains(search));
        }

        assets = assets.limit(LIMIT);
    }

    let assets = assets
        .order_by(Asset::created_at.desc())
        .order_by(Asset::id.desc())
        .get()
        .await?;

    let mut options = Vec::with_capacity(assets.len());

    for asset in assets {
        options.push(Shown::of(asset, &containers).await?);
    }

    Ok(Json(options))
}
