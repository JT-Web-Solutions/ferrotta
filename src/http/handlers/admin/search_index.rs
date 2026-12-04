use laravel::prelude::*;

use crate::search;

/// Writes the search's knowledge of every published entry anew, for when it's out of step.
pub async fn store() -> laravel::Result<Redirect> {
    search::rebuild().await?;

    Ok(Redirect::back().with("status", "settings.search.rebuilt"))
}
