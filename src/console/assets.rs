use laravel::console::{Console, command};
use laravel::storage;
use laravel::stream::TryStreamExt;

use crate::content::UPLOADS;
use crate::models::Asset;

/// Add the files in the uploads folder that the asset library doesn't know yet.
#[command("assets:import")]
async fn import_assets(console: &mut Console) -> laravel::Result<()> {
    let disk = storage::disk("public")?;
    let paths: Vec<String> = disk.files(UPLOADS).try_collect().await?;
    let mut added = 0;

    for path in paths {
        if Asset::query().filter(Asset::path.eq(&path)).exists().await? {
            continue;
        }

        let name = path.rsplit('/').next().unwrap_or(&path);
        let mime = disk.mime_type(&path).await?;

        Asset::create()
            .path(&path)
            .name(name)
            .mime(mime.as_deref().unwrap_or("application/octet-stream"))
            .size(i64::try_from(disk.size(&path).await?).unwrap_or(i64::MAX))
            .await?;

        added += 1;
    }

    console.info(format!("{added} file(s) added to the asset library."));

    Ok(())
}
