use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::Activity;

const PER_PAGE: u64 = 50;

#[laravel::query]
#[derive(Serialize)]
pub struct ActivityFilters {
    /// Text to look for in the names of users and of what they worked on.
    search: Option<String>,
}

/// What users did in the admin, the latest first.
pub async fn index(Query(filters): Query<ActivityFilters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty());

    let mut activities = Activity::query();

    if let Some(search) = search {
        activities = activities.filter(Activity::user_name.contains(search) | Activity::subject.contains(search));
    }

    let activities = activities
        .order_by(Activity::id.desc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "Admin/Activity/Index",
        props! {
            activities => activities,
            search => search,
        },
    ))
}
