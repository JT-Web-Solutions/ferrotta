use laravel::http::File;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::backups;

#[laravel::input]
#[validate(authenticated)]
pub struct NewBackup {
    /// Whether the backup holds the uploaded files too, which makes it much larger.
    files: Option<bool>,
}

pub async fn index() -> laravel::Result<Page> {
    let backups: Vec<Value> = backups::all()?
        .into_iter()
        .filter_map(|backup| {
            let file = std::fs::metadata(&backup).ok()?;
            let made: Option<Timestamp> = file.modified().ok().and_then(|made| Timestamp::try_from(made).ok());

            Some(json!({
                "name": backup.file_name()?.to_str()?,
                "size": file.len(),
                "created_at": made,
            }))
        })
        .collect();

    Ok(inertia::render(
        "Admin/Settings/Backups",
        props! {
            backups => backups,
            // Only SQLite's single file can be backed up from here.
            available => backups::are_possible(),
            // The disk every new backup is copied to as well, if one is set.
            disk => backups::disk(),
        },
    ))
}

pub async fn store(form: Valid<NewBackup>) -> laravel::Result<Redirect> {
    laravel::abort_unless(backups::are_possible(), 404)?;

    let backup = backups::create(form.files.unwrap_or(false)).await?;

    // The backup is there either way; a copy that couldn't be sent is said, not hidden.
    let status = match backups::send(&backup).await {
        Ok(_) => "settings.backups.created",
        Err(error) => {
            tracing::warn!(%error, "A backup couldn't be copied to the disk backups are sent to");

            "settings.backups.created_here_only"
        }
    };

    Ok(Redirect::back().with("status", status))
}

/// Hands out a backup's file.
pub async fn show(Params(backup): Params<String>) -> laravel::Result<File> {
    let backup = backups::find(&backup)?.or_abort(404)?;

    Ok(File::download(backup))
}

pub async fn destroy(Params(backup): Params<String>) -> laravel::Result<Redirect> {
    let backup = backups::find(&backup)?.or_abort(404)?;

    backups::delete(&backup).await?;

    Ok(Redirect::back().with("status", "settings.backups.deleted"))
}
