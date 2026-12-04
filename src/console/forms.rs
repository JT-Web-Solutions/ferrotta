use laravel::console::{Console, command};

use crate::form_uploads;

/// Remove files that visitors sent with forms they never finished
#[command("forms:prune-uploads")]
async fn prune_uploads(console: &mut Console) -> laravel::Result<()> {
    let removed = form_uploads::prune().await?;

    console.line(format!("Removed {removed} files."));

    Ok(())
}
