//! Rich text: the HTML an editor in the admin writes, as it's stored and as the site shows it.
//!
//! A picture in the text is an asset. The stored `<img>` names it in `data-asset`, and the site
//! writes the tag anew from the asset each time, so the picture's address, description, and sizes
//! are always the current ones.

use std::collections::HashMap;
use std::ops::Range;

use serde_json::Value;

use crate::images;

/// Rich text comes from a browser editor, so it's reduced to harmless formatting before it's stored.
///
/// Pictures that aren't assets are dropped. Markup without any text or picture, such as the empty
/// paragraph an editor leaves behind, counts as empty.
pub fn clean(html: &str) -> String {
    let html = ammonia::Builder::default()
        .add_tag_attributes("img", ["data-asset"])
        .clean(html)
        .to_string();
    let html = rewritten(&html, |asset| asset.map(|_| None));
    let has_content = html.contains("<img") || !ammonia::Builder::empty().clean(&html).to_string().trim().is_empty();

    if has_content { html } else { String::new() }
}

/// The assets the pictures in a text show.
pub fn asset_ids(html: &str) -> impl Iterator<Item = i64> {
    pictures(html).into_iter().filter_map(|(_, asset)| asset)
}

/// A text as the site shows it: each picture as a tag that offers every screen a fitting copy.
/// A picture whose asset is gone is left out.
pub fn shown(html: &str, assets: &HashMap<i64, Value>) -> String {
    rewritten(html, |asset| {
        let picture = assets.get(&asset?).filter(|picture| picture["is_image"] == true)?;

        Some(Some(images::tag(picture)))
    })
}

/// Writes a text anew picture by picture. `tag` answers nothing to drop a picture, `Some(None)`
/// to keep its tag as it is, and a tag to put in its place.
fn rewritten(html: &str, tag: impl Fn(Option<i64>) -> Option<Option<String>>) -> String {
    let mut text = String::with_capacity(html.len());
    let mut copied = 0;

    for (place, asset) in pictures(html) {
        text.push_str(&html[copied..place.start]);

        match tag(asset) {
            Some(Some(tag)) => text.push_str(&tag),
            Some(None) => text.push_str(&html[place.clone()]),
            None => {}
        }

        copied = place.end;
    }

    text.push_str(&html[copied..]);
    text
}

/// Where the `<img>` tags of a text are, and the asset each one names.
fn pictures(html: &str) -> Vec<(Range<usize>, Option<i64>)> {
    let mut found = Vec::new();
    let mut from = 0;

    while let Some(start) = html[from..].find("<img").map(|at| from + at) {
        let inside = start + "<img".len();
        // A `>` inside a quoted attribute doesn't end the tag.
        let mut quoted = false;
        let end = html[inside..]
            .char_indices()
            .find(|(_, c)| {
                quoted ^= *c == '"';
                !quoted && *c == '>'
            })
            .map_or(html.len(), |(at, _)| inside + at + 1);
        let is_tag = html[inside..].starts_with([' ', '>', '/']);

        if is_tag {
            found.push((start..end, asset_in(&html[inside..end])));
        }

        from = if is_tag { end } else { inside };
    }

    found
}

fn asset_in(attributes: &str) -> Option<i64> {
    let value = attributes.split_once(" data-asset=\"")?.1;

    value[..value.find('"')?].parse().ok().filter(|id| *id > 0)
}
