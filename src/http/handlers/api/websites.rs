use laravel::prelude::*;
use serde_json::{Value, json};

use crate::site;
use crate::websites::Website;

/// The websites the installation runs, the default one first.
pub async fn index() -> laravel::Result<Json<Value>> {
    let websites: Vec<Value> = Website::all().await?.iter().map(site::described_site).collect();

    Ok(Json(json!({ "data": websites })))
}
