use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api;
use crate::http::middleware::{api_access, api_rate};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/v1").middleware((api_access, api_rate)).group(|route| {
        route.get("/websites", api::websites::index);
        route.get("/addresses", api::addresses::show);
        route.get("/collections", api::collections::index);
        route.get("/collections/{collection}/entries", api::entries::index);
        route.get("/collections/{collection}/entries/{entry}", api::entries::show);
        route.get("/globals", api::globals::index);
        route.get("/globals/{set}", api::globals::show);
        route.get("/navigation", api::navigation::index);
        route.get("/navigation/{menu}", api::navigation::show);
        route.get("/taxonomies/{taxonomy}/terms", api::terms::index);
    });
}
