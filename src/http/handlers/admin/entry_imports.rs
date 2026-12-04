use std::collections::{HashMap, HashSet};

use laravel::auth::Auth;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::Value;

use crate::content::{Collection, Field, FieldType};
use crate::http::handlers::admin::entries::{self, SaveEntry, Worker};
use crate::locale;
use crate::models::User;
use crate::websites::Workspace;

const MAX_BYTES: u64 = 5 * 1024 * 1024;
const MAX_ROWS: usize = 2000;

/// The columns that every collection has, besides one per field.
const OWN_COLUMNS: [&str; 3] = ["title", "slug", "published"];

#[laravel::input]
#[validate(authenticated)]
pub struct ImportEntries {
    #[validate(required.message("validation.required"))]
    file: UploadedFile,
}

/// Something that keeps a file from being imported. A problem of a row names the row's line in
/// the file, and one of a column the column.
#[derive(Debug, Serialize, PartialEq)]
struct Problem {
    line: Option<usize>,
    column: Option<String>,
    message: String,
}

impl Problem {
    fn of_file(message: &str) -> Vec<Self> {
        vec![Self {
            line: None,
            column: None,
            message: message.to_owned(),
        }]
    }
}

pub async fn create(Params(collection): Params<String>, request: Request) -> laravel::Result<Page> {
    let collection = entries::find_collection(&collection).await?;

    Ok(page(&collection, &request, Vec::new()))
}

/// Creates an entry from every row of a CSV file, or none at all when a row has a problem.
pub async fn store(
    Params(collection): Params<String>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<ImportEntries>,
) -> laravel::Result<Response> {
    let collection = entries::find_collection(&collection).await?;
    let site = Workspace::with(&auth, &session).await?.current()?.handle.clone();

    if form.file.size() > MAX_BYTES {
        return Ok(page(&collection, form.request(), Problem::of_file("imports.file.too_large")).into_response());
    }

    let rows = match read(&collection, &form.file.bytes().await?) {
        Ok(rows) => rows,
        Err(problems) => return Ok(page(&collection, form.request(), problems).into_response()),
    };

    let mut checked = Vec::with_capacity(rows.len());
    let mut problems = Vec::new();
    let mut slugs = HashSet::new();

    for (line, row) in rows {
        match entries::examine(&collection, &row, &site, None).await? {
            Ok(entry) if slugs.insert(entry.slug.clone()) => checked.push((entry, row)),
            // The slug is free on the website, but an earlier row of the file takes it.
            Ok(_) => problems.push(Problem {
                line: Some(line),
                column: Some("slug".to_owned()),
                message: "validation.slug_taken".to_owned(),
            }),
            Err(invalid) => {
                for (field, messages) in invalid.errors() {
                    problems.extend(messages.iter().map(|message| Problem {
                        line: Some(line),
                        column: Some(field.strip_prefix("data.").unwrap_or(field).to_owned()),
                        message: message.clone(),
                    }));
                }
            }
        }
    }

    if !problems.is_empty() {
        return Ok(page(&collection, form.request(), problems).into_response());
    }

    let worker = Worker::of(&auth, locale::resolve(form.request())).await?;
    for (entry, row) in &checked {
        entries::create_checked(&collection, &site, entry, row, &worker).await?;
    }

    Ok(redirect!(entries::index, &collection.handle)
        .with("status", "imports.done")
        .into_response())
}

fn page(collection: &Collection, request: &Request, problems: Vec<Problem>) -> Page {
    let columns: Vec<&str> = OWN_COLUMNS
        .into_iter()
        .chain(importable(collection).map(|field| field.handle.as_str()))
        .collect();

    inertia::render(
        "Admin/Entries/Import",
        props! {
            collection => collection.for_admin(locale::resolve(request)),
            columns => columns,
            problems => problems,
        },
    )
}

/// The fields a column of the file can fill. A section heading stores nothing.
fn importable(collection: &Collection) -> impl Iterator<Item = &Field> {
    collection.all_fields().filter(|field| field.kind != FieldType::Section)
}

/// Reads the file's rows as entries to check, each with its line in the file.
fn read(collection: &Collection, bytes: &[u8]) -> Result<Vec<(usize, SaveEntry)>, Vec<Problem>> {
    let text = std::str::from_utf8(bytes).map_err(|_| Problem::of_file("imports.file.encoding"))?;
    let text = text.trim_start_matches('\u{feff}');
    let heading = text.lines().next().unwrap_or_default();

    // Spreadsheets set to German and other languages with a decimal comma separate by semicolon.
    let delimiter = match heading.matches(';').count() > heading.matches(',').count() {
        true => b';',
        false => b',',
    };

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .trim(csv::Trim::Headers)
        .from_reader(text.as_bytes());

    let columns: Vec<String> = reader
        .headers()
        .map_err(|_| Problem::of_file("imports.file.unreadable"))?
        .iter()
        .map(str::to_lowercase)
        .collect();

    let fields: HashMap<&str, &Field> = importable(collection)
        .map(|field| (field.handle.as_str(), field))
        .collect();

    let mut problems: Vec<Problem> = columns
        .iter()
        .filter(|column| !OWN_COLUMNS.contains(&column.as_str()) && !fields.contains_key(column.as_str()))
        .map(|column| Problem {
            line: None,
            column: Some(column.clone()),
            message: "imports.column.unknown".to_owned(),
        })
        .collect();

    if !columns.iter().any(|column| column == "title") {
        problems.extend(Problem::of_file("imports.column.title"));
    }

    if !problems.is_empty() {
        return Err(problems);
    }

    let mut rows = Vec::new();

    for record in reader.records() {
        let record = record.map_err(|_| Problem::of_file("imports.file.unreadable"))?;
        let line = record.position().map_or(0, |position| position.line() as usize);
        let cell = |name: &str| {
            columns
                .iter()
                .position(|column| column == name)
                .and_then(|index| record.get(index))
                .map(str::trim)
                .unwrap_or_default()
        };

        // A line without anything in it, such as the last one of many files, is no entry.
        if record.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }

        let data = fields
            .iter()
            .filter(|(handle, _)| columns.iter().any(|column| column == *handle))
            .map(|(handle, field)| ((*handle).to_owned(), value_of(field, cell(handle))))
            .collect();

        let slug = Some(cell("slug").to_owned()).filter(|slug| !slug.is_empty());
        let published = matches!(
            cell("published").to_lowercase().as_str(),
            "1" | "true" | "yes" | "ja" | "x"
        );

        rows.push((
            line,
            SaveEntry::imported(cell("title").to_owned(), slug, published, data),
        ));
    }

    if rows.is_empty() {
        return Err(Problem::of_file("imports.file.empty"));
    }

    if rows.len() > MAX_ROWS {
        return Err(Problem::of_file("imports.file.too_many"));
    }

    Ok(rows)
}

/// A cell's text as the value its field takes. Fields that hold a list or rows take JSON, and
/// those that link entries, terms, or files also take their ids separated by `|`.
fn value_of(field: &Field, cell: &str) -> Value {
    let links = matches!(
        field.kind,
        FieldType::Entries | FieldType::Terms | FieldType::Users | FieldType::List
    ) || field.kind.lists_assets();
    let nested = matches!(
        field.kind,
        FieldType::Group | FieldType::Blocks | FieldType::Checkboxes | FieldType::Table
    );

    if (links || nested) && cell.starts_with('[') {
        return serde_json::from_str(cell).unwrap_or_else(|_| Value::String(cell.to_owned()));
    }

    if links || field.kind == FieldType::Checkboxes {
        return cell
            .split('|')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(|part| Value::String(part.to_owned()))
            .collect();
    }

    if nested && cell.is_empty() {
        return Value::Null;
    }

    Value::String(cell.to_owned())
}
