use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

/// What one visitor sent through a form on the site.
#[model]
pub struct FormSubmission {
    pub id: i64,
    /// The handle of the form in `content/forms`.
    pub form: String,
    /// The handle of the website the form was filled in on.
    pub site: String,
    /// The answers, keyed by field handle.
    pub data: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(FormSubmission)]
pub struct FormSubmissionFactory;

impl FormSubmissionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FormSubmission> {
        create!(FormSubmission {
            form: "contact",
            site: "default",
            data: serde_json::json!({}),
        })
    }
}
