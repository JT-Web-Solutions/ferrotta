use laravel::model::model;
use laravel::time::Timestamp;

/// A folder of a container, which sorts its assets. Folders exist in the database only: a file
/// keeps its place on the disk when it's moved to another folder.
#[model]
pub struct AssetFolder {
    pub id: i64,
    pub container: String,
    /// The folder's names from the container's root down, joined by `/`, such as `team/2026`.
    pub path: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl AssetFolder {
    /// The folder's own name, without the folders above it.
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// The path of the folder this one is in. Empty at the container's root.
    pub fn parent(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(parent, _)| parent)
    }

    /// Makes sure the folder and every folder above it exist.
    pub async fn ensure(container: &str, path: &str) -> laravel::Result<()> {
        let mut built = String::new();

        for name in path.split('/').filter(|name| !name.is_empty()) {
            if !built.is_empty() {
                built.push('/');
            }

            built.push_str(name);

            let known = Self::query()
                .filter(Self::container.eq(container))
                .filter(Self::path.eq(&built))
                .exists()
                .await?;

            if !known {
                Self::create().container(container).path(&built).await?;
            }
        }

        Ok(())
    }
}
