use laravel::prelude::*;
use serde_json::{Value, json};

use crate::content::Collection;
use crate::http::handlers::api::OnSite;
use crate::site;

/// The values of every global set on a website, by the set's handle.
pub async fn index(Query(on): Query<OnSite>) -> laravel::Result<Json<Value>> {
    let website = on.website().await?;
    let globals = site::globals(&Collection::all().await?, &website).await?;

    Ok(Json(json!({ "data": globals })))
}

/// The values of one global set.
pub async fn show(Params(set): Params<String>, Query(on): Query<OnSite>) -> laravel::Result<Json<Value>> {
    let website = on.website().await?;
    let mut globals = site::globals(&Collection::all().await?, &website).await?;

    Ok(Json(json!({ "data": globals.remove(&set).or_abort(404)? })))
}
