//! The content of ferrotta's own website: its pictures, terms, entries on both websites, menus,
//! and the pictures its global values name. Everything it writes is read from the files in
//! `database/seeders/website`, so the texts can change without a new build.
//!
//! Running it again brings the entries it knows back to what the files say.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use laravel::db::seeder;
use laravel::storage;
use laravel::time::Timestamp;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::assets::{Container, MAIN};
use crate::content::Collection;
use crate::globals::GlobalSet;
use crate::models::{Asset, AssetFolder, Entry, Term};
use crate::navigation::Navigation;
use crate::websites::{DEFAULT, Website};
use crate::{admin_search, images, pages, search, tree};

const FOLDER: &str = "database/seeders/website";

/// The collections the website has, in the order their files are read.
const COLLECTIONS: [&str; 6] = ["faqs", "features", "comparisons", "articles", "blocks", "pages"];

#[seeder(without_events)]
pub async fn website() -> laravel::Result<()> {
    let websites = Website::all().await?;
    let mut known = Known {
        assets: assets().await?,
        ..Known::default()
    };

    terms(&mut known).await?;

    let mut seeds = Vec::new();

    for handle in COLLECTIONS {
        let collection = Collection::find(handle)
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("the collection `{handle}` is missing")))?
            .with_seo();
        let entries: Vec<Seed> = read(&format!("{handle}.yaml"))?;

        for seed in &entries {
            for website in &websites {
                place(&collection, website, seed, &mut known).await?;
            }
        }

        seeds.push((collection, entries));
    }

    for (collection, entries) in &seeds {
        for seed in entries {
            fill(collection, &websites, seed, &known).await?;
        }

        for website in &websites {
            tree::rebuild(collection, &website.handle, &[]).await?;
        }
    }

    menus(&known).await?;
    global_pictures(&known).await?;

    search::rebuild().await?;
    admin_search::rebuild().await?;
    pages::clear().await?;

    Ok(())
}

/// What the files name and the database knows by number.
#[derive(Default)]
struct Known {
    /// Pictures by folder and name without its ending, such as `de/dashboard`.
    assets: HashMap<String, i64>,
    /// Terms as `topics/release`.
    terms: HashMap<String, i64>,
    /// Entries as `pages/contact`, on each website by its handle.
    entries: HashMap<(String, String), i64>,
}

/// One entry of a file: what it holds in German, and what differs in English. Which of the two
/// the default website shows is up to its language.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Seed {
    key: String,
    #[serde(default)]
    template: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    de: Version,
    #[serde(default)]
    en: Option<Version>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Version {
    title: String,
    #[serde(default)]
    slug: Option<String>,
    #[serde(default)]
    data: Map<String, Value>,
}

impl Seed {
    fn on(&self, website: &Website) -> Option<&Version> {
        if website.lang == "de" {
            Some(&self.de)
        } else {
            self.en.as_ref()
        }
    }
}

fn read<T: for<'a> Deserialize<'a>>(file: &str) -> laravel::Result<T> {
    let path = Path::new(FOLDER).join(file);
    let yaml = std::fs::read_to_string(&path)?;

    serde_norway::from_str(&yaml).map_err(|problem| laravel::Error::msg(format!("`{}`: {problem}", path.display())))
}

/// Keeps every picture of the `assets` folder in the asset library, sorted into the folders
/// the files lie in, and describes it with what `assets.yaml` says.
async fn assets() -> laravel::Result<HashMap<String, i64>> {
    let container = Container::find(MAIN)
        .await?
        .ok_or_else(|| laravel::Error::msg("the main container is missing"))?;
    let descriptions: HashMap<String, String> = read("assets.yaml")?;
    let root = Path::new(FOLDER).join("assets");
    let mut known = HashMap::new();

    for file in files_below(&root) {
        let (Some(name), Some(stem), Some(mime)) = (
            file.file_name().and_then(|name| name.to_str()),
            file.file_stem().and_then(|stem| stem.to_str()),
            mime_of(&file),
        ) else {
            continue;
        };
        let folder = file
            .parent()
            .and_then(|parent| parent.strip_prefix(&root).ok())
            .and_then(Path::to_str)
            .unwrap_or_default();
        let key = if folder.is_empty() {
            stem.to_owned()
        } else {
            format!("{folder}/{stem}")
        };
        let picture = std::fs::read(&file)?;
        let size = i64::try_from(picture.len()).unwrap_or(i64::MAX);
        let side = |side: u32| i32::try_from(side).ok();
        let dimensions = images::dimensions(&picture);
        let (width, height) = (
            dimensions.and_then(|(width, _)| side(width)),
            dimensions.and_then(|(_, height)| side(height)),
        );
        let alt = descriptions.get(&key).cloned();

        let existing = Asset::query()
            .filter(Asset::container.eq(&container.handle))
            .filter(Asset::folder.eq(folder))
            .filter(Asset::name.eq(name))
            .first()
            .await?;

        let asset = match existing {
            Some(mut asset) => {
                storage::disk(&container.disk)?.put(&asset.path, picture).await?;

                // A new version gives the picture's copies new addresses, so no old one is shown.
                let version = asset.version + 1;

                asset
                    .update()
                    .size(size)
                    .width(width)
                    .height(height)
                    .alt(alt)
                    .version(version)
                    .await?;

                asset
            }
            None => {
                let extension = file
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .unwrap_or_default();
                let path = format!("{}/{}.{extension}", container.path, laravel::str::random(40));

                storage::disk(&container.disk)?.put(&path, picture).await?;
                AssetFolder::ensure(&container.handle, folder).await?;

                Asset::create()
                    .container(&container.handle)
                    .folder(folder)
                    .path(&path)
                    .name(name)
                    .mime(mime)
                    .size(size)
                    .width(width)
                    .height(height)
                    .alt(alt)
                    .await?
            }
        };

        known.insert(key, asset.id);
    }

    Ok(known)
}

fn files_below(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();

    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();

        if path.is_dir() {
            files.extend(files_below(&path));
        } else {
            files.push(path);
        }
    }

    files.sort();

    files
}

fn mime_of(file: &Path) -> Option<&'static str> {
    match file.extension()?.to_str()? {
        "webp" => Some("image/webp"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "svg" => Some("image/svg+xml"),
        _ => None,
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TermSeed {
    taxonomy: String,
    slug: String,
    de: String,
    en: String,
}

async fn terms(known: &mut Known) -> laravel::Result<()> {
    let seeds: Vec<TermSeed> = read("terms.yaml")?;

    for seed in seeds {
        let titles = json!({ "de": seed.de });
        let existing = Term::query()
            .filter(Term::taxonomy.eq(&seed.taxonomy))
            .filter(Term::slug.eq(&seed.slug))
            .first()
            .await?;

        let term = match existing {
            Some(mut term) => {
                term.update().title(&seed.en).titles(titles).await?;

                term
            }
            None => {
                Term::create()
                    .taxonomy(&seed.taxonomy)
                    .slug(&seed.slug)
                    .title(&seed.en)
                    .titles(titles)
                    .await?
            }
        };

        known.terms.insert(format!("{}/{}", seed.taxonomy, seed.slug), term.id);
    }

    Ok(())
}

/// Makes sure an entry exists on a website, still empty, so that every entry has a number
/// before any of them names another.
async fn place(collection: &Collection, website: &Website, seed: &Seed, known: &mut Known) -> laravel::Result<()> {
    let Some(version) = seed.on(website) else {
        return Ok(());
    };
    let slug = version.slug.as_deref().unwrap_or(&seed.key);
    let name = format!("{}/{}", collection.handle, seed.key);
    let origin = known.entries.get(&(name.clone(), DEFAULT.to_owned())).copied();
    let origin = origin.filter(|_| website.handle != DEFAULT);

    let existing = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle))
        .filter(Entry::slug.eq(slug))
        .first()
        .await?;

    let entry = match existing {
        Some(entry) => entry,
        None => {
            Entry::create()
                .collection(&collection.handle)
                .site(&website.handle)
                .origin_id(origin)
                .slug(slug)
                .title(&version.title)
                .data(json!({}))
                .await?
        }
    };

    known.entries.insert((name, website.handle.clone()), entry.id);

    Ok(())
}

/// Gives an entry what its file says, on every website that has it. Another website keeps only
/// the values that differ from the default website's, and takes the others over.
async fn fill(collection: &Collection, websites: &[Website], seed: &Seed, known: &Known) -> laravel::Result<()> {
    let name = format!("{}/{}", collection.handle, seed.key);
    let published_at = match seed.published_at.as_deref() {
        Some(moment) => moment
            .parse::<Timestamp>()
            .map_err(|problem| laravel::Error::msg(format!("`{name}`: {problem}")))?,
        None => laravel::now().into(),
    };
    let mut original = Map::new();

    for website in websites {
        let (Some(version), Some(id)) = (
            seed.on(website),
            known.entries.get(&(name.clone(), website.handle.clone())),
        ) else {
            continue;
        };

        // English starts from the German values, so a picture named once is found in its language.
        let mut wanted = seed.de.data.clone();
        wanted.extend(version.data.clone());

        let resolved = resolved(&Value::Object(wanted), &website.lang, known)
            .as_object()
            .cloned()
            .unwrap_or_default();
        let mut data = collection
            .validate(&resolved)
            .map_err(|problems| laravel::Error::msg(format!("`{name}` on `{}`: {problems:?}", website.handle)))?;

        if website.handle == DEFAULT {
            original = data.clone();
        } else {
            data.retain(|handle, value| original.get(handle) != Some(value));
        }

        let Some(mut entry) = Entry::find(*id).await? else {
            continue;
        };
        let moment = entry.publish_at.filter(|_| entry.published).unwrap_or(published_at);

        entry
            .update()
            .title(&version.title)
            .template(seed.template.clone())
            .published(true)
            .publish_at(Some(moment))
            .data(Value::Object(data))
            .working(None::<Value>)
            .await?;
    }

    Ok(())
}

/// A value with the names in it replaced by numbers: `@asset:dashboard` by the picture's, taken
/// from the language's folder where it has one, `@entry:pages/contact` by the entry's on the
/// default website, and `@term:topics/release` by the term's.
fn resolved(value: &Value, language: &str, known: &Known) -> Value {
    match value {
        Value::Array(items) => items
            .iter()
            .map(|item| resolved(item, language, known))
            .filter(|item| !item.is_null())
            .collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| (name.clone(), resolved(value, language, known)))
            .collect(),
        Value::String(text) => {
            if let Some(name) = text.strip_prefix("@asset:") {
                let found = known
                    .assets
                    .get(&format!("{language}/{name}"))
                    .or_else(|| known.assets.get(name));

                return found.map_or(Value::Null, |id| json!(id));
            }

            if let Some(name) = text.strip_prefix("@term:") {
                return known.terms.get(name).map_or(Value::Null, |id| json!(id));
            }

            let entry = |name: &str| known.entries.get(&(name.to_owned(), DEFAULT.to_owned())).copied();

            if let Some(name) = text.strip_prefix("@entry:") {
                return entry(name).map_or(Value::Null, |id| json!(id));
            }

            // A link field names its entry as `entry::12`.
            match text.strip_prefix("entry::@entry:") {
                Some(name) => entry(name).map_or(Value::Null, |id| json!(format!("entry::{id}"))),
                None => value.clone(),
            }
        }
        other => other.clone(),
    }
}

/// Writes the menus, whose items name their entries by number.
async fn menus(known: &Known) -> laravel::Result<()> {
    let menus: Map<String, Value> = read("navigation.yaml")?;

    for (handle, menu) in menus {
        let yaml = serde_norway::to_string(&resolved(&menu, "", known))
            .map_err(|problem| laravel::Error::msg(problem.to_string()))?;

        Navigation::parse(&handle, &yaml)
            .map_err(|problem| laravel::Error::msg(format!("the menu `{handle}`: {problem}")))?
            .save()
            .await?;
    }

    Ok(())
}

/// Sets the pictures that global sets name, which their files can't know the numbers of.
async fn global_pictures(known: &Known) -> laravel::Result<()> {
    let wanted: Map<String, Value> = read("globals.yaml")?;

    for (handle, pictures) in wanted {
        let Some(mut set) = GlobalSet::find(&handle).await? else {
            continue;
        };

        for (field, picture) in resolved(&pictures, "", known).as_object().into_iter().flatten() {
            if !picture.is_null() {
                set.data.insert(field.clone(), picture.clone());
            }
        }

        set.save().await?;
    }

    Ok(())
}
