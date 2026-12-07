use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::{Ai, Assets};
use crate::http::handlers::admin::user_impersonations::SESSION_KEY;
use crate::locale;
use crate::models::User;
use crate::roles::Role;
use crate::settings::Settings;
use crate::websites::Workspace;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let impersonator = match request
            .session()
            .ok()
            .and_then(|session| session.get::<i64>(SESSION_KEY))
        {
            Some(id) if user.is_some() => User::find(id).await?,
            _ => None,
        };

        let role = match &user {
            Some(user) => Some(Role::of(user).await?),
            None => None,
        };

        let workspace = Workspace::of(request).await?;
        let website = workspace.current().ok().map(|website| website.handle.clone());

        Ok(props! {
            // The websites the user's role works on, and the one being worked on right now.
            websites => workspace.websites.iter().map(|website| json!({
                "handle": website.handle,
                "name": website.name,
                "lang": website.lang,
                // What the addresses of the website's pages start with.
                "url": website.address("/").trim_end_matches('/'),
            })).collect::<Vec<_>>(),
            website => website,
            name => laravel::config().app.name.clone(),
            version => env!("CARGO_PKG_VERSION"),
            logo => Settings::load().await?.logo_url().await?,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale => locale::resolve(request),
            locales => locale::SUPPORTED,
            max_upload_mb => laravel::config().section::<Assets>().max_upload_mb,
            // Whether an AI service is set up, so that texts can be written for fields.
            ai => laravel::config().section::<Ai>().is_set_up(),
            auth => json!({
                "user": user.map(|user| json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "role": user.role,
                })),
                // What the user's role allows. The administrator's list is `*`, which stands for everything.
                "permissions": match &role {
                    Some(role) if role.is_admin() => vec!["*".to_owned()],
                    Some(role) => role.permissions.clone(),
                    None => Vec::new(),
                },
                // Who is really working here, while they are signed in as someone else.
                "impersonator": impersonator.map(|user| json!({ "name": user.name })),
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
