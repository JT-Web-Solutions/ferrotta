use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{MissingPage, User};
use crate::websites::Workspace;

const PER_PAGE: u64 = 50;

/// The addresses of the website being worked on that visitors asked for in vain, the most
/// wanted first.
pub async fn index(request: Request) -> laravel::Result<Page> {
    let workspace = Workspace::of(&request).await?;
    let pages = MissingPage::query()
        .filter(MissingPage::site.eq(&workspace.current()?.handle))
        .order_by(MissingPage::hits.desc())
        .order_by(MissingPage::last_hit_at.desc())
        .paginate(PER_PAGE)
        .await?;

    Ok(inertia::render(
        "Admin/Redirects/Missing",
        props! {
            pages => pages,
        },
    ))
}

/// Forgets one address, such as one that only a mistyped link asked for.
pub async fn destroy(Params(page): Params<i64>, auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let page = MissingPage::query()
        .filter(MissingPage::id.eq(page))
        .first()
        .await?
        .or_abort(404)?;

    Workspace::with(&auth, &session).await?.check(&page.site)?;
    page.delete().await?;

    Ok(Redirect::back().with("status", "redirects.missing.deleted"))
}
