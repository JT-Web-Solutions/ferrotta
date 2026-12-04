//! Lists of entries that a template asks for with `entries("news", limit=3)`.
//!
//! Templates are drawn without waiting, but entries come from the database, which has to be
//! waited for. So a page is drawn until it has everything it asked for: a drawing notes the
//! lists it misses, they are looked up, and the page is drawn again with them.

use std::cell::RefCell;
use std::cmp::Ordering;

use laravel::prelude::*;
use laravel::view::Html;
use laravel::view::minijinja::value::{Kwargs, Value as Shown};
use laravel::view::minijinja::{Error, ErrorKind, State};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::content::{Collection, FieldType};
use crate::feeds;
use crate::models::{Entry, Term};
use crate::pages;
use crate::site;
use crate::websites::Website;

/// Where a page's data holds the lists it asked for, by what was asked.
const LISTS: &str = "_lists";

/// A page that asks for other lists every time it's drawn would never be finished.
const DRAWINGS: usize = 4;

const NEWEST: &str = "-published_at";

thread_local! {
    /// The lists the template being drawn on this thread asked for and didn't get.
    static MISSED: RefCell<Vec<Wanted>> = const { RefCell::new(Vec::new()) };
}

/// A list a template asked for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Wanted {
    collection: String,
    /// `title`, `slug`, `published_at`, `position`, or a field's handle. A `-` in front turns the order around.
    sort: String,
    limit: Option<usize>,
    offset: usize,
    /// The values that fields must have, by the field's handle. A `terms` field must hold the
    /// term that's named by its slug.
    having: Map<String, Value>,
}

impl Wanted {
    fn key(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// The `entries()` function of templates: the published entries of a collection.
pub fn for_template(state: &State, collection: String, options: Kwargs) -> Result<Shown, Error> {
    let mut wanted = Wanted {
        collection,
        sort: NEWEST.to_owned(),
        limit: None,
        offset: 0,
        having: Map::new(),
    };

    for name in options.args() {
        match name {
            "sort" => wanted.sort = options.get(name)?,
            "limit" => wanted.limit = Some(options.get(name)?),
            "offset" => wanted.offset = options.get(name)?,
            // Every other name is a field whose value the entries must have.
            field => {
                let value = serde_json::to_value(options.get::<Shown>(field)?)
                    .map_err(|problem| Error::new(ErrorKind::InvalidOperation, problem.to_string()))?;

                wanted.having.insert(field.to_owned(), value);
            }
        }
    }

    let found = state
        .lookup(LISTS)
        .and_then(|lists| lists.get_item(&Shown::from(wanted.key())).ok())
        .filter(|list| !list.is_undefined());

    Ok(found.unwrap_or_else(|| {
        MISSED.with_borrow_mut(|missed| missed.push(wanted));

        Shown::from(Vec::<Shown>::new())
    }))
}

/// A page that has every list it asks for.
pub struct Drawn {
    /// The name of the template the page was drawn with, such as `site.entry`.
    pub template: String,
    /// What the template was given, with the lists it asked for.
    pub data: Value,
    /// The page's finished HTML.
    pub html: String,
}

impl IntoResponse for Drawn {
    /// Answers with the HTML as it was drawn, so the page isn't drawn once more for the answer.
    fn into_response(self) -> Response {
        Html::raw(self.html).into_response()
    }
}

/// Draws a template with the lists it asks for: once when it asks for none, and again for every
/// round of lists it turns out to need.
pub async fn draw(
    collections: &[Collection],
    template: &str,
    mut data: Value,
    website: &Website,
) -> laravel::Result<Drawn> {
    let mut lists = Map::new();
    let mut drawings = 0;

    // Every page links the feeds of its website, and knows where its search is.
    data["feeds"] = json!(feeds::of(collections, website));
    data["search_url"] = json!(website.address(pages::SEARCH));
    data["search_suggestions_url"] = json!(website.address(&format!("{}{}", pages::SEARCH, pages::SUGGESTIONS)));

    loop {
        data[LISTS] = Value::Object(lists.clone());
        MISSED.with_borrow_mut(Vec::clear);

        let html = view(template, &data).render()?.into_string();
        let missed = MISSED.take();

        drawings += 1;

        if missed.is_empty() || drawings == DRAWINGS {
            let template = template.to_owned();

            return Ok(Drawn { template, data, html });
        }

        for wanted in missed {
            if !lists.contains_key(&wanted.key()) {
                lists.insert(wanted.key(), json!(find(collections, &wanted, website).await?));
            }
        }
    }
}

async fn find(
    collections: &[Collection],
    wanted: &Wanted,
    website: &Website,
) -> laravel::Result<Vec<Map<String, Value>>> {
    let problem = |problem: String| laravel::Error::msg(format!("entries(\"{}\"): {problem}", wanted.collection));

    let collection = collections
        .iter()
        .find(|collection| collection.handle == wanted.collection)
        .ok_or_else(|| problem("there is no collection with this handle".to_owned()))?;

    let (key, descending) = match wanted.sort.strip_prefix('-') {
        Some(key) => (key, true),
        None => (wanted.sort.as_str(), false),
    };
    let is_field = |handle: &str| collection.all_fields().any(|field| field.handle == handle);

    if !matches!(key, "title" | "slug" | "published_at" | "position") && !is_field(key) {
        return Err(problem(format!(
            "`sort` names `{key}`, which is no field of the collection"
        )));
    }

    if let Some(unknown) = wanted.having.keys().find(|handle| !is_field(handle)) {
        return Err(problem(format!("`{unknown}` is no field of the collection")));
    }

    let mut having = Vec::new();

    for (handle, value) in &wanted.having {
        let taxonomy = collection
            .all_fields()
            .find(|field| &field.handle == handle && field.kind == FieldType::Terms)
            .and_then(|field| field.taxonomy.as_deref());

        having.push(match taxonomy {
            Some(taxonomy) => (handle, Sought::Term(term_id(taxonomy, value).await?)),
            None => (handle, Sought::Value(value)),
        });
    }

    let entries = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle))
        .filter(Entry::published.eq(true))
        .order_by(Entry::publish_at.desc())
        .order_by(Entry::id.desc())
        .get()
        .await?;
    let mut entries = Entry::inherited(entries).await?;

    entries.retain(|entry| having.iter().all(|(handle, sought)| has(entry, handle, sought)));

    // The newest come first already, and stay in that order among entries that sort alike.
    if wanted.sort != NEWEST {
        entries.sort_by(|one, other| {
            let order = compare(&sorted_by(one, key), &sorted_by(other, key));

            if descending { order.reverse() } else { order }
        });
    }

    let entries: Vec<Entry> = entries
        .into_iter()
        .skip(wanted.offset)
        .take(wanted.limit.unwrap_or(usize::MAX))
        .collect();

    site::entries(collections, collection, &entries, website).await
}

/// What a template wants a field to hold.
enum Sought<'a> {
    Value(&'a Value),
    /// The id of a term, or nothing when no term has the slug that was named.
    Term(Option<i64>),
}

/// The id of the term a template names by its slug, as in `entries("blog", topics="rust")`, or by
/// the term itself, as in `entries("blog", topics=term)`.
async fn term_id(taxonomy: &str, named: &Value) -> laravel::Result<Option<i64>> {
    let Some(slug) = named.as_str().or_else(|| named.get("slug")?.as_str()) else {
        return Ok(None);
    };

    let term = Term::query()
        .filter(Term::taxonomy.eq(taxonomy))
        .filter(Term::slug.eq(slug))
        .first()
        .await?;

    Ok(term.map(|term| term.id))
}

/// Whether an entry's field holds a value. An empty field is the same as one that's switched off.
fn has(entry: &Entry, handle: &str, sought: &Sought<'_>) -> bool {
    let stored = entry.data.get(handle);

    match sought {
        Sought::Term(id) => id.is_some_and(|id| holds(stored, id)),
        Sought::Value(value) => match stored {
            Some(stored) => stored == *value,
            None => matches!(value, Value::Null | Value::Bool(false)),
        },
    }
}

/// Whether a stored list of ids, such as a `terms` field's, has an id in it.
pub fn holds(stored: Option<&Value>, id: i64) -> bool {
    stored
        .and_then(Value::as_array)
        .is_some_and(|ids| ids.iter().any(|held| held.as_i64() == Some(id)))
}

fn sorted_by(entry: &Entry, key: &str) -> Value {
    match key {
        "title" => json!(entry.title),
        "slug" => json!(entry.slug),
        "published_at" => json!(entry.publish_at),
        // Where the entry stands in its collection's tree of pages.
        "position" => json!(entry.position),
        handle => entry.data.get(handle).cloned().unwrap_or_default(),
    }
}

/// Numbers by size, everything else as text without regard to case. Empty values come last.
fn compare(one: &Value, other: &Value) -> Ordering {
    let is_empty = |value: &Value| value.is_null() || value.as_str().is_some_and(str::is_empty);

    match (is_empty(one), is_empty(other)) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }

    if let (Some(one), Some(other)) = (one.as_f64(), other.as_f64()) {
        return one.total_cmp(&other);
    }

    let text = |value: &Value| match value {
        Value::String(text) => text.to_lowercase(),
        other => other.to_string(),
    };

    text(one).cmp(&text(other))
}
