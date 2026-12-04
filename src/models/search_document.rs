use laravel::model::model;
use laravel::search::Searchable;
use laravel::time::Timestamp;

/// What the site's search knows of one published entry: its text, without markup.
///
/// The table is the index of the search in the database, and what a search service such as
/// Meilisearch is given.
#[model(searchable)]
pub struct SearchDocument {
    pub id: i64,
    pub entry_id: i64,
    /// The handle of the website the entry belongs to.
    #[search(filterable)]
    pub site: String,
    #[search(filterable)]
    pub collection: String,
    #[search(weight = 3)]
    pub title: String,
    #[search]
    pub body: String,
    /// Title and body in lowercase, which the search in the database compares with.
    pub words: String,
    pub publish_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Searchable for SearchDocument {}
