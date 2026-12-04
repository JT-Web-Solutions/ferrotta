use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::models::{MissingPage, Redirection, User};
use crate::redirects;
use crate::websites::Workspace;

const PER_PAGE: u64 = 50;
const SOURCE_LENGTH: usize = 255;
const TARGET_LENGTH: usize = 2000;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveRedirect {
    source: Option<String>,
    target: Option<String>,
    status: Option<i32>,
}

#[laravel::query]
#[derive(Serialize)]
pub struct RedirectFilters {
    /// Text to look for in both addresses.
    search: Option<String>,
}

#[laravel::query]
pub struct Prefilled {
    /// The address the new redirect is for, when it comes from the list of pages that weren't found.
    source: Option<String>,
}

/// The redirects of the website being worked on.
pub async fn index(Query(filters): Query<RedirectFilters>, request: Request) -> laravel::Result<Page> {
    let workspace = Workspace::of(&request).await?;
    let missing = MissingPage::query()
        .filter(MissingPage::site.eq(&workspace.current()?.handle))
        .count()
        .await?;
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty());

    let mut redirections = Redirection::query().filter(Redirection::site.eq(&workspace.current()?.handle));

    if let Some(search) = search {
        redirections = redirections.filter(Redirection::source.contains(search) | Redirection::target.contains(search));
    }

    let redirections = redirections
        .order_by(Redirection::source.asc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "Admin/Redirects/Index",
        props! {
            redirects => redirections,
            search => search,
            missing => missing,
        },
    ))
}

pub async fn create(Query(prefilled): Query<Prefilled>) -> Page {
    inertia::render(
        "Admin/Redirects/Create",
        props! {
            source => prefilled.source,
        },
    )
}

pub async fn store(auth: Auth<User>, session: Session, form: Valid<SaveRedirect>) -> laravel::Result<Redirect> {
    let site = Workspace::with(&auth, &session).await?.current()?.handle.clone();
    let checked = check(&form, &site, None).await?;

    redirects::forget_missing(&site, &checked.source).await?;

    Redirection::create()
        .site(site)
        .source(checked.source)
        .target(checked.target)
        .status(checked.status)
        .await?;

    Ok(redirect!(index).with("status", "redirects.created"))
}

pub async fn edit(Params(redirection): Params<i64>, auth: Auth<User>, session: Session) -> laravel::Result<Page> {
    let redirection = find(&auth, &session, redirection).await?;

    Ok(inertia::render(
        "Admin/Redirects/Edit",
        props! {
            redirect => redirection,
        },
    ))
}

pub async fn update(
    Params(redirection): Params<i64>,
    auth: Auth<User>,
    session: Session,
    form: Valid<SaveRedirect>,
) -> laravel::Result<Redirect> {
    let mut redirection = find(&auth, &session, redirection).await?;
    let checked = check(&form, &redirection.site, Some(&redirection)).await?;

    // A redirect an editor changed is theirs from then on.
    redirection
        .update()
        .source(checked.source)
        .target(checked.target)
        .status(checked.status)
        .automatic(false)
        .await?;

    Ok(Redirect::back().with("status", "redirects.updated"))
}

pub async fn destroy(
    Params(redirection): Params<i64>,
    auth: Auth<User>,
    session: Session,
) -> laravel::Result<Redirect> {
    find(&auth, &session, redirection).await?.delete().await?;

    Ok(redirect!(index).with("status", "redirects.deleted"))
}

/// A redirect of one of the websites the user works on.
async fn find(auth: &Auth<User>, session: &Session, id: i64) -> laravel::Result<Redirection> {
    let redirection = Redirection::query()
        .filter(Redirection::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;

    Workspace::with(auth, session).await?.check(&redirection.site)?;

    Ok(redirection)
}

/// A redirect's values once they passed the rules.
struct Checked {
    source: String,
    target: String,
    status: i32,
}

async fn check(form: &SaveRedirect, site: &str, editing: Option<&Redirection>) -> laravel::Result<Checked> {
    let mut errors = InvalidInput::new();
    let source = redirects::normalized(form.source.as_deref().unwrap_or_default().trim());
    let target = form.target.as_deref().unwrap_or_default().trim();
    // The address `/` is what an empty field is normalized to as well.
    let source_given = form.source.as_deref().is_some_and(|source| !source.trim().is_empty());

    if !source_given {
        errors.add("source", "validation.required");
    } else if source.chars().count() > SOURCE_LENGTH {
        errors.add("source", "validation.too_long");
    } else if !redirects::is_source(source) {
        errors.add("source", "validation.redirect_source");
    } else {
        let taken = Redirection::query()
            .filter(Redirection::site.eq(site))
            .filter(Redirection::source.eq(source))
            .first()
            .await?
            .is_some_and(|other| Some(other.id) != editing.map(|redirection| redirection.id));

        if taken {
            errors.add("source", "validation.redirect_taken");
        }
    }

    if target.is_empty() {
        errors.add("target", "validation.required");
    } else if target.chars().count() > TARGET_LENGTH {
        errors.add("target", "validation.redirect_target_long");
    } else if !redirects::is_target(target) {
        errors.add("target", "validation.redirect_target");
    } else if target.contains('*') && !redirects::covers_folder(source) {
        errors.add("target", "validation.redirect_rest");
    } else if redirects::normalized(target) == source {
        errors.add("target", "validation.redirect_loop");
    }

    let status = form.status.unwrap_or(redirects::MOVED_FOR_GOOD);

    if ![redirects::MOVED_FOR_GOOD, redirects::AWAY_FOR_NOW].contains(&status) {
        errors.add("status", "validation.redirect_status");
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(Checked {
        source: source.to_owned(),
        target: target.to_owned(),
        status,
    })
}
