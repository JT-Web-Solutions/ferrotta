use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::api::OnSite;
use crate::site;

/// The terms of a taxonomy, by their titles on the website.
pub async fn index(Params(taxonomy): Params<String>, Query(on): Query<OnSite>) -> laravel::Result<Json<Value>> {
    let website = on.website().await?;
    let mut taxonomies = site::taxonomies(&website).await?;

    Ok(Json(json!({ "data": taxonomies.remove(&taxonomy).or_abort(404)? })))
}
