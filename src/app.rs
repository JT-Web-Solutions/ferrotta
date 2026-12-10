use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::view::minijinja::Value;
use laravel::{Application, inertia, model};

use crate::config::services::{Mailgun, Proxies, Smtp};
use crate::form_pages;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::images;
use crate::lists;
use crate::locale;
use crate::mail::mailgun::MailgunTransport;
use crate::mail::smtp::SmtpTransport;
use crate::models::User;
use crate::routes;
use crate::settings::Tracking;
use crate::site;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_config(|config, _| {
            config.mail.add_mailer("mailgun", MailerConfig::custom("mailgun"));
            config.mail.add_mailer("smtp", MailerConfig::custom("smtp"));
        })
        .with_services(|app| {
            app.mail().extend("mailgun", async |app, _| {
                Ok(MailgunTransport::new(app.config().section::<Mailgun>().clone()))
            });
            app.mail().extend("smtp", async |app, _| {
                SmtpTransport::new(app.config().section::<Smtp>())
            });
        })
        .with_views(|views, config| {
            views.share("app_name", config.app.name.clone());

            views.minijinja(|environment| {
                environment.add_function("trans", |key: &str, locale: &str| locale::translate(locale, key));
                environment.add_function("year", || laravel::now().year());
                environment.add_function("image", images::for_template);
                environment.add_function("entries", lists::for_template);
                environment.add_function("form", form_pages::for_template);
                environment.add_function("srcset", images::srcset_for_template);
                environment.add_function("picture", images::tag_for_template);
                environment.add_function("trackers", || Value::from_serialize(Tracking::for_template()));
                environment.add_function("privacy_url", |website: &str| Tracking::privacy_for_template(website));
                environment.add_filter("filesize", site::file_size);
            });
        })
        .with_errors(|errors, _| {
            // A form that was open for too long is refused with the same status as someone
            // without access, so the page has to be told which of the two it explains.
            errors.render(|_: &TokenMismatch, request, status| {
                if request.wants_json() {
                    return None;
                }

                let page = view("errors.page", data! { status => status.as_u16(), expired => true });

                Some((status, page).into_response())
            });
        })
        .with_middleware(|middleware, config| {
            // A reverse proxy usually terminates TLS, so redirects must keep its `https://`.
            if let Some(proxies) = config.section::<Proxies>().trusted() {
                middleware.trust_proxies(proxies);
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
