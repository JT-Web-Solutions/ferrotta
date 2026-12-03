use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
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
    pub title: String,
    #[default]
    pub published: bool,
    /// When the entry went live, or when it will while it's still unpublished.
    pub publish_at: Option<Timestamp>,
    /// The template of the entry's page, when it isn't the one its collection uses.
    pub template: Option<String>,
    /// The values of the collection's fields, keyed by field handle.
    pub data: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Entry {
    /// Whether the entry waits for its publication date.
    pub fn is_scheduled(&self) -> bool {
        !self.published && self.publish_at.is_some()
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
