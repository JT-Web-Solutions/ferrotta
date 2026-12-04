use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::locale;
use crate::models::User;
use crate::publishing;
use crate::roles::Role;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let role = Role::of(&user).await?;
    // The entries that wait for an approval the user may give.
    let reviews: Vec<Value> = publishing::waiting_for(&user, &role)
        .await?
        .into_iter()
        .map(|(collection, entry, workflow, review)| {
            json!({
                "collection": collection.handle,
                "collection_title": collection.title.in_locale(locale),
                "entry": entry.id,
                "title": entry.candidate().title,
                "step": workflow.steps[review.step].title.in_locale(locale),
                "by": review.by_name,
                "at": review.at,
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { frameworkVersion => laravel::VERSION, reviews => reviews },
    ))
}
