use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One piece of content in a collection, such as a page or an article.
#[model]
pub struct Entry {
    pub id: i64,
    /// The handle of the collection in `content/collections`.
    pub collection: String,
    /// The handle of the website the entry belongs to.
    #[default]
    pub site: String,
    /// The entry of the default website this one was made from. Where this entry's `data` has
    /// no value for a field, the origin's value counts.
    pub origin_id: Option<i64>,
    pub slug: String,
    /// The page the entry is below, in a collection that arranges its entries as a tree.
    pub parent_id: Option<i64>,
    /// Where the entry stands among the collection's entries, in a tree.
    #[default]
    pub position: i32,
    /// The slugs from the top of the tree down to the entry, such as `services/design`. See
    /// [`crate::tree`].
    pub path: Option<String>,
    pub title: String,
    #[default]
    pub published: bool,
    /// When the entry went live, or when it will while it's still unpublished.
    pub publish_at: Option<Timestamp>,
    /// The template of the entry's page, when it isn't the one its collection uses.
    pub template: Option<String>,
    /// The values of the collection's fields, keyed by field handle.
    pub data: Value,
    /// What a published entry will hold once its changes go live, as a [`Content`]. Only
    /// collections that keep versions use it.
    pub working: Option<Value>,
    /// The approval the entry waits for, as a [`Review`].
    pub review: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// What an editor writes into an entry, apart from when and whether it's published.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Content {
    pub title: String,
    pub slug: String,
    pub template: Option<String>,
    pub data: Value,
}

/// An entry's wait for approval.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    /// The step of the collection's workflow that has to approve next, counted from 0.
    pub step: usize,
    /// Who asked for the approval.
    pub by: i64,
    pub by_name: String,
    pub at: Timestamp,
    /// When the entry is to go live once it's approved. Without a date, right away.
    pub publish_at: Option<Timestamp>,
}

impl Entry {
    /// Whether the entry waits for its publication date.
    pub fn is_scheduled(&self) -> bool {
        !self.published && self.publish_at.is_some()
    }

    /// What the entry's row holds: what's live, or the draft of an entry that isn't.
    pub fn content(&self) -> Content {
        Content {
            title: self.title.clone(),
            slug: self.slug.clone(),
            template: self.template.clone(),
            data: self.data.clone(),
        }
    }

    /// What the entry will hold once it's published: its unpublished changes if it has any.
    pub fn candidate(&self) -> Content {
        self.working
            .clone()
            .and_then(|working| serde_json::from_value(working).ok())
            .unwrap_or_else(|| self.content())
    }

    /// The entry as editors and previews see it, with its unpublished changes in place.
    pub fn with_candidate(mut self) -> Self {
        let Content {
            title,
            slug,
            template,
            data,
        } = self.candidate();

        (self.title, self.slug, self.template, self.data) = (title, slug, template, data);

        self
    }

    /// The approval the entry waits for, if any.
    pub fn in_review(&self) -> Option<Review> {
        self.review
            .clone()
            .and_then(|review| serde_json::from_value(review).ok())
    }

    /// The entries with the values they take over from their origins filled in, in the same order.
    pub async fn inherited(mut entries: Vec<Self>) -> laravel::Result<Vec<Self>> {
        let ids: Vec<i64> = entries.iter().filter_map(|entry| entry.origin_id).collect();

        if ids.is_empty() {
            return Ok(entries);
        }

        let origins = Self::query().filter(Self::id.is_in(ids)).get().await?;

        for entry in &mut entries {
            if let Some(origin) = origins.iter().find(|origin| Some(origin.id) == entry.origin_id) {
                entry.inherit(origin);
            }
        }

        Ok(entries)
    }

    /// Fills in the values of another entry for every field this one has no value of its own for.
    pub fn inherit(&mut self, origin: &Self) {
        let mut data = origin.data.as_object().cloned().unwrap_or_default();

        data.extend(self.data.as_object().cloned().unwrap_or_default());

        self.data = Value::Object(data);
    }
}

#[factory(Entry)]
pub struct EntryFactory;

impl EntryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Entry> {
        let title = fake.sentence();

        create!(Entry {
            collection: "pages",
            slug: fake.unique().slug(),
            title: title,
            data: serde_json::json!({}),
        })
    }
}
