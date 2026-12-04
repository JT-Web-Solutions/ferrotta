//! Webhooks tell other applications that the site's content changed, so a website built
//! elsewhere can fetch it anew. Every address set up in the admin gets a signed message.

use hmac::{Hmac, KeyInit, Mac};
use laravel::context;
use serde_json::{Value, json};
use sha2::Sha256;

use crate::content::Collection;
use crate::content_files;
use crate::jobs::NotifyWebhook;
use crate::models::{Entry, Term, Webhook};
use crate::websites::Website;
use content_files::Stamps;

const ANNOUNCED: &str = "webhooks.announced";

/// How secrets start, so that one found in a file or a log can be told apart from other secrets.
const PREFIX: &str = "whsec_";

/// Sets up an address, and gives back its record with the secret, which can't be read again.
pub async fn create(url: &str) -> laravel::Result<(Webhook, String)> {
    let secret = format!("{PREFIX}{}", laravel::str::random(40));
    let webhook = Webhook::create().url(url).secret(secret.clone()).await?;

    Ok((webhook, secret))
}

/// Whether messages can be sent to an address.
pub fn is_address(url: &str) -> bool {
    ["http://", "https://"]
        .iter()
        .any(|scheme| url.strip_prefix(scheme).is_some_and(|rest| !rest.is_empty()))
        && !url.contains(char::is_whitespace)
}

/// What a message is signed with: the SHA-256 HMAC of its body, as `sha256=…`.
pub fn signature(secret: &str, body: &str) -> laravel::Result<String> {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|error| laravel::Error::msg(error.to_string()))?;

    mac.update(body.as_bytes());

    let signature: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();

    Ok(format!("sha256={signature}"))
}

/// Tells every address what happened.
pub async fn announce(event: &str, data: Value) -> laravel::Result<()> {
    // Saving once may update a model several times, which is one change to whoever listens.
    let change = format!("{event}:{data}");
    let mut announced: Vec<String> = context::get_hidden(ANNOUNCED).unwrap_or_default();

    if announced.contains(&change) {
        return Ok(());
    }

    announced.push(change);
    context::add_hidden(ANNOUNCED, announced);

    let webhooks = Webhook::query().get().await?;

    if webhooks.is_empty() {
        return Ok(());
    }

    let body = json!({ "event": event, "sent_at": laravel::now().timestamp().to_string(), "data": data }).to_string();

    for webhook in webhooks {
        NotifyWebhook {
            webhook_id: webhook.id,
            event: event.to_owned(),
            body: body.clone(),
        }
        .dispatch()
        .await?;
    }

    Ok(())
}

/// Tells what happened to an entry visitors can see, or could until now.
pub async fn announce_entry(event: &str, entry: &Entry) -> laravel::Result<()> {
    let collection = Collection::find(&entry.collection).await?;
    let websites = Website::all().await?;
    let website = websites.iter().find(|website| website.handle == entry.site);
    let url = collection
        .and_then(|collection| collection.url_of(entry))
        .zip(website)
        .map(|(path, website)| website.address(&path));

    announce(
        &format!("entry.{event}"),
        json!({
            "id": entry.id,
            "collection": entry.collection,
            "site": entry.site,
            "slug": entry.slug,
            "title": entry.title,
            "url": url,
        }),
    )
    .await
}

pub async fn announce_term(event: &str, term: &Term) -> laravel::Result<()> {
    announce(
        &format!("term.{event}"),
        json!({ "id": term.id, "taxonomy": term.taxonomy, "slug": term.slug, "title": term.title }),
    )
    .await
}

/// Tells which globals and menus were saved or deleted since `before`. They live in files of the
/// content folder, so they're found by comparing the folder.
pub async fn announce_content_changes(before: &Stamps, after: &Stamps) -> laravel::Result<()> {
    let changed = after
        .iter()
        .filter(|(file, state)| before.get(*file) != Some(state))
        .map(|(file, _)| ("updated", file));
    let deleted = before
        .keys()
        .filter(|file| !after.contains_key(*file))
        .map(|file| ("deleted", file));

    for (event, file) in changed.chain(deleted) {
        let Some((folder, name)) = file.split_once('/') else {
            continue;
        };
        let kind = match folder {
            "globals" => "global",
            "navigation" => "menu",
            _ => continue,
        };

        announce(
            &format!("{kind}.{event}"),
            json!({ "handle": name.strip_suffix(".yaml").unwrap_or(name) }),
        )
        .await?;
    }

    Ok(())
}
