use laravel::prelude::*;
use serde_json::{Value, json};

use crate::content::Collection;
use crate::http::handlers::api::OnSite;
use crate::site;

/// The collections, each with its title in the website's language.
pub async fn index(Query(on): Query<OnSite>) -> laravel::Result<Json<Value>> {
    let website = on.website().await?;
    let collections: Vec<Value> = Collection::all()
        .await?
        .iter()
        .map(|collection| site::described(collection, &website))
        .collect();

    Ok(Json(json!({ "data": collections })))
}
