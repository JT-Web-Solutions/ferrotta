use laravel::console::{Console, command};

use crate::content_files;

/// Bring the content folder's files into the database, where `CONTENT_STORE=database` keeps
/// the site's structure. What the database holds already stays as it is.
#[command("content:import")]
async fn import_content(
    console: &mut Console,
    /// Replace what the database holds with the folder's files, deleted ones included.
    #[arg(long)]
    overwrite: bool,
) -> laravel::Result<u8> {
    if !content_files::in_database() {
        console.info("The structure is kept in the content folder, so there's nothing to import.");

        return Ok(0);
    }

    let imported = content_files::import(overwrite).await?;

    console.success(format!("Files brought into the database: {imported}."));

    Ok(0)
}
