use laravel::model::model;
use laravel::time::Timestamp;

/// One thing a user did in the admin.
#[model]
pub struct Activity {
    pub id: i64,
    pub user_id: Option<i64>,
    /// The user's name at the time, which stays readable after the user is deleted.
    pub user_name: String,
    /// The name of whoever was signed in as the user, if someone was.
    pub impersonator: Option<String>,
    /// `created`, `updated`, `deleted`, `published`, `unpublished`, or `signed_in`.
    pub action: String,
    /// What was worked on: `entry`, `term`, `asset`, `user`, `redirect`, or one of the kinds of
    /// files in the content folder, such as `collection` or `role`.
    pub kind: String,
    /// The title or name of what was worked on.
    pub subject: String,
    /// Where the subject belongs, such as an entry's collection.
    pub detail: Option<String>,
    /// The handle of the website, for what belongs to one.
    pub site: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
