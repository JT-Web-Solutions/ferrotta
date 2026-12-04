use laravel::model::model;
use laravel::time::Timestamp;

/// A key that lets another application read the site's content through the API.
#[model]
pub struct ApiToken {
    pub id: i64,
    /// What the token is for, such as the name of the application that uses it.
    pub name: String,
    /// The SHA-256 hash of the token. The token itself is shown once and never stored.
    #[serde(skip)]
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
