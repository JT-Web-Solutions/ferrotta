use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::Assets;
use crate::locale;
use crate::models::{User, UserPolicy};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            version => env!("CARGO_PKG_VERSION"),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale => locale::resolve(request),
            locales => locale::SUPPORTED,
            max_upload_mb => laravel::config().section::<Assets>().max_upload_mb,
            auth => json!({
                "user": user.map(|user| json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "role": user.role,
                })),
                "can": { "administer": request.can(UserPolicy::administer, ()).await? },
            }),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
