use laravel::http::UploadedFile;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::storage;
use laravel::time::Timestamp;

use crate::content::UPLOADS;

/// A file an editor uploaded, such as a picture or a PDF, kept on the public disk.
#[model]
pub struct Asset {
    pub id: i64,
    /// The file's place on the public disk, which is also what an entry's image field stores.
    pub path: String,
    /// The name editors see and search for. It starts out as the uploaded file's name.
    pub name: String,
    pub mime: String,
    /// The file's size in bytes.
    pub size: i64,
    /// What a picture shows, for visitors who can't see it.
    pub alt: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Asset {
    /// Stores an uploaded file on the public disk and remembers it.
    ///
    /// The file's type must already be checked: it's taken from the file's contents, and a file
    /// without a recognizable type is stored as plain data.
    pub async fn keep(file: &UploadedFile) -> laravel::Result<Self> {
        let path = file.store(UPLOADS).disk("public").await?;
        let name: String = file.client_name().chars().take(255).collect();

        Self::create()
            .path(&path)
            .name(if name.trim().is_empty() {
                path.as_str()
            } else {
                name.trim()
            })
            .mime(file.content_type().unwrap_or("application/octet-stream"))
            .size(i64::try_from(file.size()).unwrap_or(i64::MAX))
            .await
    }

    pub fn is_image(&self) -> bool {
        self.mime.starts_with("image/")
    }

    /// The address the file is served at.
    pub async fn url(&self) -> laravel::Result<String> {
        storage::disk("public")?.url(&self.path).await
    }

    /// Removes the file from the disk and forgets it.
    pub async fn remove(self) -> laravel::Result<()> {
        storage::disk("public")?.delete(&self.path).await?;

        self.delete().await
    }
}

#[factory(Asset)]
pub struct AssetFactory;

impl AssetFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Asset> {
        let name = fake.unique().slug();

        create!(Asset {
            path: format!("{UPLOADS}/{name}.png"),
            name: format!("{name}.png"),
            mime: "image/png",
            size: 1024,
        })
    }
}
