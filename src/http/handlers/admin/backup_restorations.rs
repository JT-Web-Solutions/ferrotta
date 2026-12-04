use laravel::prelude::*;

use crate::backups;
use crate::pages;

/// Puts back what a backup holds, in place of what's there now.
pub async fn store(Params(backup): Params<String>) -> laravel::Result<Redirect> {
    let backup = backups::find(&backup)?.or_abort(404)?;

    if let Err(error) = backups::restore_live(&backup).await {
        tracing::error!(%error, "A backup couldn't be restored");

        return Ok(Redirect::back().with("status", "settings.backups.restore_failed"));
    }

    pages::clear().await?;

    Ok(Redirect::back().with("status", "settings.backups.restored"))
}
