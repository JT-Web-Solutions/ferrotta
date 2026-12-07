use std::collections::HashMap;
use std::sync::LazyLock;

use laravel::prelude::*;

use crate::settings::Settings;

pub const SUPPORTED: [&str; 2] = ["en", "de"];
pub const DEFAULT: &str = "en";
pub const SESSION_KEY: &str = "locale";

/// The language someone chose for the admin. Until they do, it's the one the installation was
/// set up in, which is English unless another was chosen then.
pub fn resolve(request: &Request) -> &'static str {
    request
        .session()
        .ok()
        .and_then(|session| session.get::<String>(SESSION_KEY))
        .as_deref()
        .and_then(supported)
        .or_else(Settings::language_now)
        .unwrap_or(DEFAULT)
}

pub fn supported(tag: &str) -> Option<&'static str> {
    let language = tag.trim().split(['-', '_']).next()?;

    SUPPORTED
        .into_iter()
        .find(|locale| locale.eq_ignore_ascii_case(language))
}

static TRANSLATIONS: LazyLock<HashMap<&str, HashMap<String, String>>> = LazyLock::new(|| {
    let parse = |json| serde_json::from_str(json).expect("the language files are valid JSON");

    HashMap::from([
        ("en", parse(include_str!("../resources/lang/en.json"))),
        ("de", parse(include_str!("../resources/lang/de.json"))),
    ])
});

/// Translates a key from `resources/lang`, falling back to English and then to the key itself.
pub fn translate(locale: &str, key: &str) -> String {
    // A language tag such as `de-AT` is answered in its language.
    [supported(locale).unwrap_or(DEFAULT), DEFAULT]
        .into_iter()
        .find_map(|locale| TRANSLATIONS.get(locale)?.get(key))
        .map_or_else(|| key.to_owned(), Clone::clone)
}
