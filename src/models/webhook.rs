use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::time::Timestamp;

/// An address that's told when the site's content changes.
#[model]
pub struct Webhook {
    pub id: i64,
    pub url: String,
    /// What messages to the address are signed with, so it can tell they come from here.
    #[serde(skip)]
    pub secret: Encrypted<String>,
    /// The status the address answered the last message with. Nothing while it wasn't reached.
    pub last_status: Option<i32>,
    pub last_sent_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
