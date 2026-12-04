use laravel::prelude::*;

use crate::api;
use crate::http::handlers::admin::entry_previews;
use crate::settings::Settings;

/// Shows an entry as it is saved to whoever was given a link to its preview, until the link
/// runs out. Nobody has to be signed in for it.
pub async fn show(Params((entry, token)): Params<(i64, String)>) -> laravel::Result<Response> {
    laravel::abort_unless(api::allows_preview(entry, &token), 404)?;

    let elsewhere = Settings::load().await?.api.preview_url;

    entry_previews::open(entry, elsewhere, token).await
}
