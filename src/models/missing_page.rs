use laravel::model::model;
use laravel::time::Timestamp;

/// An address of a website that visitors asked for and that led nowhere.
#[model]
pub struct MissingPage {
    pub id: i64,
    /// The handle of the website the address belongs to.
    pub site: String,
    /// The address inside the website, such as `/old`.
    pub path: String,
    /// How often visitors asked for it.
    #[default]
    pub hits: i64,
    pub last_hit_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
