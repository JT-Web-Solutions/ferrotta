use laravel::model::model;
use laravel::search::Searchable;
use laravel::time::Timestamp;

/// What the admin's search knows of one thing editors work on: an entry, a term, a file, or a
/// user. Unlike the site's search, it knows drafts and entries without a page too.
///
/// The table is the index of the search in the database, and what a search service is given as
/// an index of its own, apart from the one visitors search.
#[model(searchable)]
pub struct AdminSearchDocument {
    pub id: i64,
    /// What the document stands for, one of the kinds in [`crate::admin_search`].
    #[search(filterable)]
    pub kind: String,
    /// The id of the entry, term, file, or user.
    pub record_id: i64,
    /// The handle of the website an entry belongs to. Empty for everything else.
    #[search(filterable)]
    pub site: String,
    /// The handle of an entry's collection, a term's taxonomy, or a file's container.
    #[search(filterable)]
    pub scope: String,
    #[search(weight = 3)]
    pub title: String,
    #[search]
    pub body: String,
    /// Title and body in lowercase, which the search in the database compares with.
    pub words: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Searchable for AdminSearchDocument {}
