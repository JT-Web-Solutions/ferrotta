use laravel::prelude::*;

/// The settings start with the page cache, which is the part people change most.
pub async fn index() -> Redirect {
    redirect!(super::page_cache_settings::edit)
}
