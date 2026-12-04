use laravel::prelude::*;
use serde_json::{Value, json};

use crate::content::Collection;
use crate::http::handlers::api::OnSite;
use crate::site;

/// Every menu of a website with its items, by the menu's handle.
pub async fn index(Query(on): Query<OnSite>) -> laravel::Result<Json<Value>> {
    let website = on.website().await?;
    let menus = site::menus(&Collection::all().await?, None, &website).await?;

    Ok(Json(json!({ "data": menus })))
}

/// The items of one menu.
pub async fn show(Params(menu): Params<String>, Query(on): Query<OnSite>) -> laravel::Result<Json<Value>> {
    let website = on.website().await?;
    let mut menus = site::menus(&Collection::all().await?, None, &website).await?;

    Ok(Json(json!({ "data": menus.remove(&menu).or_abort(404)? })))
}
