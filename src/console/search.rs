use laravel::console::{Console, command};

use crate::search;

/// Write the search's knowledge of every published entry anew.
#[command("search:rebuild")]
async fn rebuild_search(console: &mut Console) -> laravel::Result<u8> {
    let documents = search::rebuild().await?;

    console.success(format!("The search was rebuilt. Pages it knows: {documents}."));

    Ok(0)
}
