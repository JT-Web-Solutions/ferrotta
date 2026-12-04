//! The files visitors send along with a form. They're kept on the private disk, where only the
//! admin reaches them, and each answer holds the file's name, size, and place.

use laravel::http::UploadedFile;
use laravel::storage;
use laravel::stream::TryStreamExt;
use serde_json::{Value, json};

use crate::config::services::Forms;
use crate::models::FormSubmission;

const DISK: &str = "local";
const FOLDER: &str = "form-uploads";

/// The kinds of file a form takes, by the end of the file's name.
pub const EXTENSIONS: [&str; 20] = [
    "jpg", "jpeg", "png", "gif", "webp", "heic", "pdf", "txt", "csv", "doc", "docx", "xls", "xlsx", "ppt", "pptx",
    "odt", "ods", "odp", "rtf", "zip",
];

/// The largest file a form takes, in megabytes.
pub fn max_megabytes() -> u64 {
    laravel::config().section::<Forms>().max_upload_mb
}

/// Checks a file a visitor sent and keeps it, answering with what the submission holds of it.
pub async fn keep(form: &str, file: &UploadedFile) -> laravel::Result<Result<Value, &'static str>> {
    let name = shown_name(file.client_name());
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_lowercase());

    if !extension.is_some_and(|extension| EXTENSIONS.contains(&extension.as_str())) {
        return Ok(Err("validation.upload_type"));
    }

    if file.size() > max_megabytes() * 1024 * 1024 {
        return Ok(Err("validation.upload_too_large"));
    }

    // The file gets a random name on the disk; the visitor's name for it is only ever shown.
    let path = file.store(format!("{FOLDER}/{form}")).disk(DISK).await?;

    Ok(Ok(json!({ "name": name, "path": path, "size": file.size() })))
}

/// Whether a file input was left empty, which browsers send as a file without a name.
pub fn is_empty(file: &UploadedFile) -> bool {
    file.size() == 0 && file.client_name().is_empty()
}

/// Whether an answer is a file this module keeps.
pub fn is_kept(answer: &Value) -> bool {
    place(answer).is_some() && answer["name"].is_string() && answer["size"].is_u64()
}

/// Where a kept file lies on the disk, if the answer is one.
fn place(answer: &Value) -> Option<&str> {
    answer["path"]
        .as_str()
        .filter(|path| path.starts_with(&format!("{FOLDER}/")) && !path.contains(".."))
}

/// The file of an answer, as a download under the name the visitor gave it.
pub fn download(answer: &Value) -> laravel::Result<Option<storage::FileResponse>> {
    let Some(path) = place(answer).filter(|_| is_kept(answer)) else {
        return Ok(None);
    };

    Ok(Some(
        storage::disk(DISK)?
            .download(path)?
            .name(answer["name"].as_str().unwrap_or_default()),
    ))
}

/// Removes the file of an answer, if it is one.
pub async fn forget(answer: &Value) -> laravel::Result<()> {
    if let Some(path) = place(answer) {
        storage::disk(DISK)?.delete(path).await?;
    }

    Ok(())
}

/// Removes every file a submission holds.
pub async fn forget_submission(submission: &FormSubmission) -> laravel::Result<()> {
    for answer in submission.data.as_object().into_iter().flat_map(|data| data.values()) {
        forget(answer).await?;
    }

    Ok(())
}

/// Removes every file that was sent through a form.
pub async fn forget_form(form: &str) -> laravel::Result<()> {
    storage::disk(DISK)?
        .delete_directory(&format!("{FOLDER}/{form}"))
        .await?;

    Ok(())
}

/// What an answer tells the world outside about its file: not where it lies.
pub fn described(answer: &Value) -> Value {
    if is_kept(answer) {
        json!({ "name": answer["name"], "size": answer["size"] })
    } else {
        answer.clone()
    }
}

/// Removes files that no submission holds and that are older than a day: what visitors sent
/// with forms they never finished, or replaced by another file.
pub async fn prune() -> laravel::Result<usize> {
    let disk = storage::disk(DISK)?;
    let files: Vec<String> = disk.all_files(FOLDER).try_collect().await?;
    let day_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(24 * 60 * 60);
    let mut held = std::collections::HashSet::new();

    for submission in FormSubmission::query().get().await? {
        held.extend(
            submission
                .data
                .as_object()
                .into_iter()
                .flat_map(|data| data.values())
                .filter_map(|answer| place(answer).map(str::to_owned)),
        );
    }

    let mut removed = 0;

    for file in files {
        if !held.contains(&file)
            && disk
                .last_modified(&file)
                .await?
                .is_some_and(|changed| changed < day_ago)
        {
            disk.delete(&file).await?;
            removed += 1;
        }
    }

    Ok(removed)
}

/// A file's name as it's shown: without folders, control characters, or more than 150 characters.
fn shown_name(name: &str) -> String {
    name.rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(150)
        .collect::<String>()
        .trim()
        .to_owned()
}
