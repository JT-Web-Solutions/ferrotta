use laravel::model::model;
use laravel::time::Timestamp;

/// A file of the content folder that's kept in the database instead, for servers whose disk
/// doesn't last.
#[model]
pub struct ContentFile {
    pub id: i64,
    /// The file's place in the content folder, such as `collections/pages.yaml`.
    pub path: String,
    /// What the file holds. `None` marks a file that was deleted.
    pub body: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
