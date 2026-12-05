use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::assets::Container;
use crate::config::services::{Ai, Assets, Content, Site};
use crate::content::Collection;
use crate::content_files;
use crate::globals::GlobalSet;
use crate::models::{Asset, Entry, User};
use crate::navigation::Navigation;
use crate::settings::Settings;

/// Facts that belong together, such as everything about the server.
#[derive(Serialize)]
struct Group {
    /// The translation key of the group's heading.
    title: &'static str,
    facts: Vec<Fact>,
}

#[derive(Serialize)]
struct Fact {
    /// The translation key of what the value is.
    label: &'static str,
    value: String,
}

fn fact(label: &'static str, value: impl ToString) -> Fact {
    Fact {
        label,
        value: value.to_string(),
    }
}

/// Shows what the application runs on and how it's set up, without anything secret.
pub async fn show() -> laravel::Result<Page> {
    let config = laravel::config();
    let cache = Settings::load().await?.cache;

    let groups = vec![
        Group {
            title: "settings.system.application",
            facts: vec![
                fact("settings.system.version", env!("CARGO_PKG_VERSION")),
                fact("settings.system.framework", laravel::VERSION),
                fact("settings.system.rust", env!("ferrotta_RUSTC_VERSION")),
                fact(
                    "settings.system.build",
                    if cfg!(debug_assertions) { "debug" } else { "release" },
                ),
                fact("settings.system.environment", &config.app.env),
                fact("settings.system.debug", config.app.debug),
                fact("settings.system.url", &config.app.url),
            ],
        },
        Group {
            title: "settings.system.server",
            facts: vec![
                fact("settings.system.os", std::env::consts::OS),
                fact("settings.system.architecture", std::env::consts::ARCH),
                fact(
                    "settings.system.processors",
                    std::thread::available_parallelism().map_or(1, usize::from),
                ),
                fact("settings.system.process", std::process::id()),
                fact("settings.system.base_path", absolute(&config.app.base_path)),
                if content_files::in_database() {
                    fact("settings.system.content_path", "CONTENT_STORE=database")
                } else {
                    fact(
                        "settings.system.content_path",
                        absolute(&config.app.base_path.join(&config.section::<Content>().path)),
                    )
                },
            ],
        },
        Group {
            title: "settings.system.services",
            facts: vec![
                fact("settings.system.database", &config.database.default),
                fact("settings.system.cache", &config.cache.default),
                fact(
                    "settings.system.session",
                    format!("{:?}", config.session.driver).to_lowercase(),
                ),
                fact("settings.system.queue", &config.queue.default),
                fact("settings.system.mail", &config.mail.default),
                fact("settings.system.disk", &config.filesystems.default),
                fact("settings.system.ai", config.section::<Ai>().is_set_up()),
            ],
        },
        Group {
            title: "settings.system.site",
            facts: vec![
                fact("settings.system.locale", &config.section::<Site>().locale),
                fact("settings.system.page_cache", cache.enabled),
                fact(
                    "settings.system.max_upload",
                    format!("{} MB", config.section::<Assets>().max_upload_mb),
                ),
                fact("settings.system.collections", Collection::all().await?.len()),
                fact("settings.system.entries", Entry::query().count().await?),
                fact("settings.system.global_sets", GlobalSet::all().await?.len()),
                fact("settings.system.menus", Navigation::all().await?.len()),
                fact("settings.system.containers", Container::all().await?.len()),
                fact("settings.system.assets", Asset::query().count().await?),
                fact("settings.system.users", User::query().count().await?),
            ],
        },
    ];

    Ok(inertia::render("Admin/Settings/System", props! { groups => groups }))
}

fn absolute(path: &std::path::Path) -> String {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}
