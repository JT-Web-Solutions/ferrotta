use laravel::queue::{Queueable, job};

use crate::images::{self, Variant};

/// Makes the smaller copies of one picture that the site's pages offer, before a visitor's
/// browser asks for them.
#[derive(Queueable)]
pub struct WarmPicture {
    pub asset_id: i64,
    /// The names of the copies, as [`Variant::name`] gives them.
    pub names: Vec<String>,
}

#[job(timeout = 10.minutes())]
impl WarmPicture {
    pub async fn handle(self) -> laravel::Result<()> {
        for variant in self.names.iter().filter_map(|name| Variant::parse(name)) {
            // A picture deleted since the pages were drawn has nothing left to make.
            if images::file(self.asset_id, &variant).await?.is_none() {
                return Ok(());
            }
        }

        Ok(())
    }
}
