use std::collections::HashMap;
use std::sync::LazyLock;

use laravel::prelude::*;

pub const SUPPORTED: [&str; 2] = ["en", "de"];
pub const DEFAULT: &str = "en";
pub const SESSION_KEY: &str = "locale";

/// The locale the visitor chose, falling back to their browser's language.
pub fn resolve(request: &Request) -> &'static str {
    let chosen = request
        .session()
        .ok()
        .and_then(|session| session.get::<String>(SESSION_KEY));

    chosen
        .as_deref()
        .and_then(supported)
        .or_else(|| request.header("accept-language").and_then(preferred))
        .unwrap_or(DEFAULT)
}

pub fn supported(tag: &str) -> Option<&'static str> {
    let language = tag.trim().split(['-', '_']).next()?;

    SUPPORTED
        .into_iter()
        .find(|locale| locale.eq_ignore_ascii_case(language))
}

// Browsers already list languages in order of preference, so quality values are ignored.
fn preferred(accept_language: &str) -> Option<&'static str> {
    accept_language
        .split(',')
        .filter_map(|range| range.split(';').next())
        .find_map(supported)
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
