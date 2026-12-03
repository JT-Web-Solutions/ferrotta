use laravel::prelude::*;

use crate::site;

/// Tells search engines what to leave alone and where the sitemap is.
///
/// A hidden site still lets them read its pages: only then do they see that each page asks not
/// to be listed. It just has no sitemap to point to.
pub async fn show() -> laravel::Result<Response> {
    let mut rules = String::from("User-agent: *\nDisallow: /admin\n");

    if !site::is_hidden().await? {
        let site = laravel::config().app.url.trim_end_matches('/').to_owned();

        rules.push_str(&format!("\nSitemap: {site}/sitemap.xml\n"));
    }

    Ok(rules.with_header("content-type", "text/plain; charset=utf-8"))
}
