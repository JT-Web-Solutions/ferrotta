use laravel::prelude::*;
use laravel::view::{data, view};

use crate::content::Collection;
use crate::form_pages::{self, Place, Progress};
use crate::forms::Form;
use crate::lists;
use crate::site;
use crate::websites::Website;

/// The template of a form's own page.
const PAGE: &str = "site._form-page";

#[laravel::query]
pub struct Asked {
    /// The handle of the website the form is filled in on.
    site: Option<String>,
    /// Asked by the site's script, which wants the form alone rather than a whole page.
    fragment: Option<String>,
}

/// Shows a form where the visitor left it: on a page of its own, or alone for a page that holds it.
pub async fn show(
    Params(form): Params<String>,
    Query(asked): Query<Asked>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    let form = Form::find(&form).await?.or_abort(404)?;
    let websites = Website::all().await?;
    let website = asked_website(&websites, request.header("host"), asked.site.as_deref());
    let progress: Progress = session.get(&Progress::key(&form)).unwrap_or_default();

    if asked.fragment.is_some() {
        return alone(&form, website, &session, progress).await;
    }

    let shown = drawn(&form, website, &session, progress).await?;
    let collections = Collection::all().await?;
    let path = format!("/forms/{}", form.handle);
    let mut page = site::plain(&collections, website, &form.title.in_locale(website.locale()), &path).await?;

    page["form"] = shown;

    Ok(lists::draw(&collections, PAGE, page, website).await?.into_response())
}

/// The form alone, as the site's script puts it into a page.
pub(super) async fn alone(
    form: &Form,
    website: &Website,
    session: &Session,
    progress: Progress,
) -> laravel::Result<Response> {
    let shown = drawn(form, website, session, progress).await?;

    Ok(view(
        form_pages::TEMPLATE,
        data! { form => shown, site => site::described_site(website) },
    )
    .into_response())
}

/// What the template is given for the visitor's progress. A message that was sent and the
/// mistakes on a page are shown once, so they're gone from the session afterward.
async fn drawn(
    form: &Form,
    website: &Website,
    session: &Session,
    mut progress: Progress,
) -> laravel::Result<serde_json::Value> {
    let closed = form.closed().await?.filter(|_| !progress.sent);
    let place = Place {
        site: &website.handle,
        locale: website.locale(),
        live: true,
    };
    let mut shown = form_pages::shown(form, &place, &progress, closed);
    let key = Progress::key(form);

    if progress.sent {
        // Only after sending does a visitor go on to another address.
        shown["go"] = serde_json::json!(form.redirect);
        session.forget(&key);
    } else if !progress.errors.is_empty() {
        progress.errors.clear();
        session.put(&key, &progress);
    }

    Ok(shown)
}

/// The website a form is filled in on: the one that was asked for, if the domain has it.
pub(super) fn asked_website<'a>(websites: &'a [Website], host: Option<&str>, asked: Option<&str>) -> &'a Website {
    let here = Website::on_host(websites, host);

    here.iter()
        .find(|website| Some(website.handle.as_str()) == asked)
        .or(here.first())
        .copied()
        .unwrap_or(&websites[0])
}
