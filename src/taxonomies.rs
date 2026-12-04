//! The taxonomies that sort entries, such as topics or tags. Each one is defined in
//! `content/taxonomies/{handle}.yaml`; its terms live in the database.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::content::{self, Collection, FieldType, Label};
use crate::models::Term;
use crate::websites::Website;

/// Where a route puts the term's slug.
const SLUG: &str = "{slug}";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Taxonomy {
    /// The file's name without `.yaml`, which fields and templates name the taxonomy by.
    #[serde(skip)]
    pub handle: String,
    pub title: Label,
    /// The address of the terms' pages on the site, such as `/topics/{slug}`. Without one, the
    /// terms have no pages of their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
}

impl Taxonomy {
    /// Every taxonomy, ordered by handle.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let mut handles = Vec::new();

        // A site without a taxonomies folder simply has no taxonomies yet.
        if let Ok(mut files) = tokio::fs::read_dir(directory()).await {
            while let Some(file) = files.next_entry().await? {
                let path = file.path();

                if path.extension().is_some_and(|extension| extension == "yaml")
                    && let Some(handle) = path.file_stem().and_then(|stem| stem.to_str())
                {
                    handles.push(handle.to_owned());
                }
            }
        }

        handles.sort();

        let mut taxonomies = Vec::with_capacity(handles.len());

        for handle in handles {
            taxonomies.extend(Self::find(&handle).await?);
        }

        Ok(taxonomies)
    }

    /// Whether a name can be a taxonomy's handle. Templates read `taxonomies.{handle}`, so it's
    /// made like a field's handle.
    pub fn is_handle(handle: &str) -> bool {
        Collection::is_field_handle(handle) && handle.starts_with(|c: char| c.is_ascii_lowercase())
    }

    /// Whether a pattern can be a taxonomy's route: a folder of its own that ends in `{slug}`.
    pub fn is_route(route: &str) -> bool {
        Collection::is_route(route) && Collection::folder_of(route).is_some()
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        // Handles come from URLs, so anything that could leave the taxonomies folder is no taxonomy.
        if !Self::is_handle(handle) {
            return Ok(None);
        }

        let path = directory().join(format!("{handle}.yaml"));

        let Ok(yaml) = tokio::fs::read_to_string(&path).await else {
            return Ok(None);
        };

        Self::parse(handle, &yaml)
            .map(Some)
            .map_err(|problem| laravel::Error::msg(format!("`{}` isn't a valid taxonomy: {problem}", path.display())))
    }

    /// Reads a taxonomy from the contents of its YAML file, or says what's wrong with it.
    pub fn parse(handle: &str, yaml: &str) -> Result<Self, String> {
        let mut taxonomy: Self = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        taxonomy.handle = handle.to_owned();
        taxonomy.check()?;

        Ok(taxonomy)
    }

    fn check(&self) -> Result<(), String> {
        if !Self::is_handle(&self.handle) {
            return Err(format!("`{}` can't be a taxonomy's handle", self.handle));
        }

        match &self.route {
            Some(route) if !Self::is_route(route) || Collection::is_reserved_route(route) => Err(format!(
                "the route `{route}` must look like `/topics/{SLUG}` and stay clear of the admin"
            )),
            _ => Ok(()),
        }
    }

    /// Writes the taxonomy to its YAML file, creating the taxonomies folder if needed.
    pub async fn save(&self) -> laravel::Result<()> {
        self.check().map_err(laravel::Error::msg)?;

        let yaml = serde_norway::to_string(self).map_err(|error| laravel::Error::msg(error.to_string()))?;
        let directory = directory();
        let path = directory.join(format!("{}.yaml", self.handle));
        // Writing next to the file and renaming keeps a half-written file from ever being read.
        let draft = directory.join(format!(".{}.yaml.tmp", self.handle));

        tokio::fs::create_dir_all(&directory).await?;
        tokio::fs::write(&draft, yaml).await?;
        tokio::fs::rename(&draft, &path).await?;

        Ok(())
    }

    /// Removes the taxonomy's YAML file. Its terms are a separate matter.
    pub async fn delete(self) -> laravel::Result<()> {
        tokio::fs::remove_file(directory().join(format!("{}.yaml", self.handle))).await?;

        Ok(())
    }

    /// The path of the page that lists the taxonomy's terms, such as `/topics`.
    pub fn list_path(&self) -> Option<&str> {
        self.route.as_deref().and_then(Collection::folder_of)
    }

    /// The path of the page of the term with this slug, when the terms have pages.
    pub fn url_for(&self, slug: &str) -> Option<String> {
        self.route.as_deref().map(|route| route.replace(SLUG, slug))
    }

    /// The slug of the term a path asks for, when the path fits the taxonomy's route.
    pub fn slug_for<'a>(&self, path: &'a str) -> Option<&'a str> {
        let folder = self.route.as_deref()?.strip_suffix(SLUG)?;
        let slug = path.strip_prefix(folder)?.trim_end_matches('/');

        (!slug.is_empty() && !slug.contains('/')).then_some(slug)
    }

    /// The handles of a collection's fields that hold terms of this taxonomy. Fields inside
    /// groups and blocks aren't among them.
    pub fn fields_of<'a>(&self, collection: &'a Collection) -> Vec<&'a str> {
        collection
            .all_fields()
            .filter(|field| field.kind == FieldType::Terms && field.taxonomy.as_deref() == Some(&self.handle))
            .map(|field| field.handle.as_str())
            .collect()
    }

    /// A term as templates see it on a website.
    pub fn shown(&self, term: &Term, website: &Website) -> Value {
        json!({
            "id": term.id,
            "title": term.title_on(website),
            "slug": term.slug,
            "taxonomy": self.handle,
            "url": self.url_for(&term.slug).map(|path| website.address(&path)),
        })
    }

    /// What templates know about the taxonomy itself.
    pub fn described(&self, website: &Website) -> Value {
        json!({
            "handle": self.handle,
            "title": self.title.in_locale(website.locale()),
            // Where the taxonomy's terms are listed, or nothing without such a page.
            "url": self.list_path().map(|path| website.address(path)),
        })
    }
}

fn directory() -> PathBuf {
    content::folder("taxonomies")
}
