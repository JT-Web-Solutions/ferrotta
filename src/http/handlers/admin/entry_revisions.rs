use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::entries::versioned;
use crate::models::{EntryRevision, User};

/// What an entry held at one point of its history, for comparing it with another point.
pub async fn show(
    Params((collection, entry, revision)): Params<(String, i64, i64)>,
    auth: Auth<User>,
    session: Session,
) -> laravel::Result<Json<Value>> {
    let (_, entry) = versioned((collection, entry), &auth, &session).await?;
    let revision = EntryRevision::query()
        .filter(EntryRevision::entry_id.eq(entry.id))
        .filter(EntryRevision::id.eq(revision))
        .first()
        .await?
        .or_abort(404)?;

    Ok(Json(json!({
        "id": revision.id,
        "title": revision.title,
        "slug": revision.slug,
        "template": revision.template,
        "data": revision.data,
    })))
}
