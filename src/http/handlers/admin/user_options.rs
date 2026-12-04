use laravel::prelude::*;
use serde::Serialize;

use crate::models::User;

const LIMIT: u64 = 20;

#[laravel::query]
pub struct Wanted {
    /// Text to look for in names.
    search: Option<String>,
    /// Comma-separated ids to look up instead, such as the users a field already names.
    ids: Option<String>,
}

#[derive(Serialize)]
pub struct UserOption {
    id: i64,
    title: String,
}

/// The users a `users` field can name. Every editor sees their names, and nothing else of them.
pub async fn index(Query(wanted): Query<Wanted>) -> laravel::Result<Json<Vec<UserOption>>> {
    let mut found = User::query();

    if let Some(ids) = &wanted.ids {
        let ids: Vec<i64> = ids.split(',').filter_map(|id| id.trim().parse().ok()).collect();

        found = found.filter(User::id.is_in(ids));
    } else {
        if let Some(search) = wanted
            .search
            .as_deref()
            .map(str::trim)
            .filter(|search| !search.is_empty())
        {
            found = found.filter(User::name.contains(search));
        }

        found = found.limit(LIMIT);
    }

    let options = found.order_by(User::name).get().await?;

    Ok(Json(
        options
            .into_iter()
            .map(|user| UserOption {
                id: user.id,
                title: user.name,
            })
            .collect(),
    ))
}
