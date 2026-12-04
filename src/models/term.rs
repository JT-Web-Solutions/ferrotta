use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::websites::Website;

/// One of the words a taxonomy sorts entries by, such as a tag or a category.
#[model]
pub struct Term {
    pub id: i64,
    /// The handle of the taxonomy in `content/taxonomies`.
    pub taxonomy: String,
    /// What the term is called in addresses and templates, the same on every website.
    pub slug: String,
    pub title: String,
    /// What the term is called on other websites than the default one, by the website's handle.
    pub titles: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Term {
    /// What the term is called on a website: its name there, or the one every website shares.
    pub fn title_on(&self, website: &Website) -> &str {
        self.titles
            .get(&website.handle)
            .and_then(Value::as_str)
            .filter(|title| !title.is_empty())
            .unwrap_or(&self.title)
    }

    /// Whether a text can be a term's slug: lowercase letters, digits, and hyphens.
    pub fn is_slug(slug: &str) -> bool {
        !slug.is_empty()
            && slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }
}

#[factory(Term)]
pub struct TermFactory;

impl TermFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Term> {
        create!(Term {
            taxonomy: "topics",
            slug: fake.unique().slug(),
            title: fake.word(),
            titles: serde_json::json!({}),
        })
    }
}
