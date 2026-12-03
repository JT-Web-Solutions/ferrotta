//! The user documentation in `docs/`, as the admin's help panel reads and searches it.

use std::path::PathBuf;

use serde::Serialize;

use crate::locale;

const MAX_HITS: usize = 20;
const EXCERPT_WORDS_BEFORE: usize = 8;
const EXCERPT_WORDS: usize = 30;

/// A page in the language asked for, or in English while its translation is missing.
#[derive(Serialize)]
pub struct Page {
    pub page: String,
    pub locale: &'static str,
    pub markdown: String,
}

/// A section of a page that contains what was searched for.
#[derive(Serialize)]
pub struct Hit {
    page: String,
    /// The page's title.
    title: String,
    /// The section's heading, which is empty for the text right below the title.
    heading: String,
    anchor: String,
    excerpt: String,
}

fn folder() -> PathBuf {
    laravel::config().app.base_path.join("docs")
}

pub async fn page(locale: &'static str, name: &str) -> Option<Page> {
    // Page names come from URLs, so anything that could leave the docs folder is no page.
    let is_name = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

    if !is_name {
        return None;
    }

    for locale in [locale, locale::DEFAULT] {
        let path = folder().join(locale).join(format!("{name}.md"));

        if let Ok(markdown) = tokio::fs::read_to_string(path).await {
            return Some(Page {
                page: name.to_owned(),
                locale,
                markdown,
            });
        }
    }

    None
}

/// The sections that contain every word of `query`, best match first.
pub async fn search(locale: &'static str, query: &str) -> std::io::Result<Vec<Hit>> {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();

    if terms.is_empty() {
        return Ok(Vec::new());
    }

    let mut hits = Vec::new();

    for name in page_names().await? {
        // The overview only links to the other pages, so its hits would repeat theirs.
        if name == "index" {
            continue;
        }

        if let Some(page) = page(locale, &name).await {
            hits.extend(hits_in(&page, &terms));
        }
    }

    hits.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    hits.truncate(MAX_HITS);

    Ok(hits.into_iter().map(|(_, hit)| hit).collect())
}

/// English is the source of every translation, so its folder knows every page.
async fn page_names() -> std::io::Result<Vec<String>> {
    let mut files = tokio::fs::read_dir(folder().join(locale::DEFAULT)).await?;
    let mut names = Vec::new();

    while let Some(file) = files.next_entry().await? {
        let path = file.path();

        if path.extension().is_some_and(|extension| extension == "md")
            && let Some(name) = path.file_stem().and_then(|name| name.to_str())
        {
            names.push(name.to_owned());
        }
    }

    names.sort();

    Ok(names)
}

struct Section<'a> {
    heading: &'a str,
    body: Vec<&'a str>,
}

fn sections(markdown: &str) -> Vec<Section<'_>> {
    let mut sections = vec![Section {
        heading: "",
        body: Vec::new(),
    }];
    let mut in_code = false;

    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }

        let heading = line.trim_start_matches('#');

        if !in_code && heading.len() < line.len() && heading.starts_with(' ') {
            sections.push(Section {
                heading: heading.trim(),
                body: Vec::new(),
            });
        } else if let Some(section) = sections.last_mut() {
            section.body.push(line);
        }
    }

    sections
}

fn hits_in(page: &Page, terms: &[String]) -> Vec<(usize, Hit)> {
    let sections = sections(&page.markdown);
    // The first heading is the page's title, and the text below it introduces the page.
    let title = sections.get(1).map_or("", |section| section.heading);
    let title_lower = title.to_lowercase();

    sections
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(index, section)| {
            let is_introduction = index == 1;
            let text = plain(&section.body.join(" "));
            let heading_lower = section.heading.to_lowercase();
            let text_lower = text.to_lowercase();

            let mut score = 0;

            for term in terms {
                let in_heading = heading_lower.contains(term.as_str());
                let in_text = text_lower.matches(term.as_str()).count();

                if !in_heading && in_text == 0 {
                    return None;
                }

                score += in_text.min(5) + if in_heading { 20 } else { 0 };

                if title_lower.contains(term.as_str()) {
                    score += 5;
                }
            }

            let hit = Hit {
                page: page.page.clone(),
                title: plain(title),
                heading: if is_introduction {
                    String::new()
                } else {
                    plain(section.heading)
                },
                anchor: if is_introduction {
                    String::new()
                } else {
                    anchor(section.heading)
                },
                excerpt: excerpt(&text, terms),
            };

            Some((score, hit))
        })
        .collect()
}

/// The id the help panel gives a heading, which is the one GitHub gives it too.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '-')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
}

/// Markdown as the text a reader sees, closely enough for an excerpt.
fn plain(markdown: &str) -> String {
    let mut text = String::with_capacity(markdown.len());
    let mut rest = markdown;

    // Link targets and tags such as `<kbd>` aren't text, and neither are the marks around it.
    while let Some(start) = [rest.find("]("), rest.find('<')].into_iter().flatten().min() {
        text.push_str(&rest[..start]);

        let (close, skip) = if rest[start..].starts_with('<') {
            ('>', 1)
        } else {
            (')', 2)
        };

        match rest[start + skip..].find(close) {
            Some(end) => rest = &rest[start + skip + end + 1..],
            None => {
                rest = &rest[start + skip..];
            }
        }
    }

    text.push_str(rest);

    for marker in ["[!NOTE]", "[!WARNING]", "[!IMPORTANT]"] {
        text = text.replace(marker, "");
    }

    text.replace(['*', '`', '[', ']', '|', '>'], " ")
        .split_whitespace()
        .filter(|word| !word.chars().all(|c| c == '-' || c == ':'))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The words around the first place a search term appears.
fn excerpt(text: &str, terms: &[String]) -> String {
    let words: Vec<&str> = text.split(' ').collect();
    let found = words
        .iter()
        .position(|word| {
            let word = word.to_lowercase();

            terms.iter().any(|term| word.contains(term.as_str()))
        })
        .unwrap_or(0);

    let start = found.saturating_sub(EXCERPT_WORDS_BEFORE);
    let end = (start + EXCERPT_WORDS).min(words.len());
    let mut excerpt = words[start..end].join(" ");

    if start > 0 {
        excerpt.insert(0, '…');
    }

    if end < words.len() {
        excerpt.push('…');
    }

    excerpt
}
