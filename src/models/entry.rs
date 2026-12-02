use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

/// One piece of content in a collection, such as a page or an article.
#[model]
pub struct Entry {
    pub id: i64,
    /// The handle of the collection in `content/collections`.
    pub collection: String,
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
