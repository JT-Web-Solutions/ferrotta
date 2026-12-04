use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

/// What an entry held at one point of its history, and what was done with it then.
#[model]
pub struct EntryRevision {
    pub id: i64,
    pub entry_id: i64,
    /// Who did it. Nothing once that user was deleted; their name stays.
    pub user_id: Option<i64>,
    pub user_name: String,
    /// What happened: `saved`, `submitted`, `approved`, `rejected`, `withdrawn`, `published`,
    /// `unpublished`, `discarded`, or `restored`.
    pub event: String,
    /// What the person said about it, such as why an entry was sent back.
    pub note: Option<String>,
    pub title: String,
    pub slug: String,
    pub template: Option<String>,
    pub data: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
