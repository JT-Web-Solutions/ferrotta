//! Backups hold everything an installation can't get back from its code: the database, the
//! content folder, and the files that were uploaded to the server. Each is one `.tar.gz` file.

use std::fs::File;
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use laravel::db;
use laravel::prelude::Dates;

use crate::config::services::{Backups, Content};

/// What the database is called inside a backup.
const DATABASE: &str = "database.sqlite";

/// The folder of the content structure inside a backup.
const CONTENT: &str = "content";

/// The folder of the uploaded files inside a backup.
const FILES: &str = "files";

const PREFIX: &str = "crust-";
const SUFFIX: &str = ".tar.gz";

/// The folder backups are kept in.
pub fn folder() -> PathBuf {
    let config = laravel::config();

    config.app.base_path.join(&config.section::<Backups>().path)
}

/// Every backup there is, the newest first.
pub fn all() -> laravel::Result<Vec<PathBuf>> {
    let Ok(files) = std::fs::read_dir(folder()) else {
        return Ok(Vec::new());
    };

    let mut backups: Vec<PathBuf> = files
        .filter_map(|file| file.ok().map(|file| file.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(PREFIX) && name.ends_with(SUFFIX))
        })
        .collect();

    // The names hold the time they were made at, so their order is the backups' order.
    backups.sort();
    backups.reverse();

    Ok(backups)
}

/// Writes a backup of the database and the content folder, and of the uploaded files unless
/// they're left out, and says where it is.
pub async fn create(with_files: bool) -> laravel::Result<PathBuf> {
    let folder = folder();

    tokio::fs::create_dir_all(&folder).await?;

    let name = format!("{PREFIX}{}{SUFFIX}", laravel::now().format("%Y-%m-%d-%H%M%S"));
    let archive = folder.join(&name);
    // A copy the database writes itself is whole even while the site is being used.
    let snapshot = folder.join(format!(".{name}.sqlite"));
    let _ = tokio::fs::remove_file(&snapshot).await;
    let target = snapshot.to_string_lossy().into_owned();

    // Inside a transaction the database can't write a copy, so its file is copied as it stands.
    if db::query!("VACUUM INTO {target}").statement().await.is_err() {
        tokio::fs::copy(database_file().await?, &snapshot).await?;
    }

    let content = content_folder();
    let files = with_files.then(files_folder);
    let packed = {
        let (archive, snapshot) = (archive.clone(), snapshot.clone());

        tokio::task::spawn_blocking(move || pack(&archive, &snapshot, &content, files.as_deref())).await
    };

    let _ = tokio::fs::remove_file(&snapshot).await;

    match packed {
        Ok(Ok(())) => Ok(archive),
        Ok(Err(error)) => {
            let _ = tokio::fs::remove_file(&archive).await;

            Err(error.into())
        }
        Err(error) => Err(laravel::Error::msg(error.to_string())),
    }
}

/// Deletes all but the newest backups, and says how many went.
pub fn prune(keep: usize) -> laravel::Result<usize> {
    let outdated: Vec<PathBuf> = all()?.into_iter().skip(keep).collect();

    for backup in &outdated {
        std::fs::remove_file(backup)?;
    }

    Ok(outdated.len())
}

/// Puts back what a backup holds: the database, the content folder, and the uploaded files if
/// the backup has them. What's there now is replaced. A running server keeps answering from the
/// database it opened, so it has to be restarted.
pub async fn restore(archive: &Path) -> laravel::Result<()> {
    let database = database_file().await?;
    let unpacked = folder().join(format!(".restore-{}", std::process::id()));
    let (content, files) = (content_folder(), files_folder());
    let archive = archive.to_owned();

    tokio::task::spawn_blocking(move || {
        let _ = std::fs::remove_dir_all(&unpacked);
        std::fs::create_dir_all(&unpacked)?;

        let restored = unpack(&archive, &unpacked).and_then(|()| {
            if !unpacked.join(DATABASE).is_file() {
                return Err(std::io::Error::other("the file holds no database, so it's no backup"));
            }

            // What's left of the database's unwritten changes belongs to the one that's replaced.
            for leftover in ["-wal", "-shm", "-journal"] {
                let _ = std::fs::remove_file(format!("{database}{leftover}"));
            }

            std::fs::rename(unpacked.join(DATABASE), &database)?;
            replace(&unpacked.join(CONTENT), &content)?;
            replace(&unpacked.join(FILES), &files)
        });

        let _ = std::fs::remove_dir_all(&unpacked);

        restored
    })
    .await
    .map_err(|error| laravel::Error::msg(error.to_string()))??;

    Ok(())
}

/// The file the database lives in.
async fn database_file() -> laravel::Result<String> {
    db::query!("SELECT file FROM pragma_database_list WHERE name = 'main'")
        .scalar::<String>()
        .await?
        .filter(|file| !file.is_empty())
        .ok_or_else(|| laravel::Error::msg("the database isn't a file, so it can't be backed up or put back"))
}

fn content_folder() -> PathBuf {
    let config = laravel::config();

    config.app.base_path.join(&config.section::<Content>().path)
}

/// Where the files live that were uploaded to this server: assets, and what forms were sent.
fn files_folder() -> PathBuf {
    laravel::config().app.storage_path("app")
}

fn pack(archive: &Path, database: &Path, content: &Path, files: Option<&Path>) -> std::io::Result<()> {
    let mut tar = tar::Builder::new(GzEncoder::new(File::create(archive)?, Compression::default()));

    tar.append_path_with_name(database, DATABASE)?;

    if content.is_dir() {
        tar.append_dir_all(CONTENT, content)?;
    }

    // Only folders hold uploads. The files next to them are databases.
    for folder in files.into_iter().flat_map(std::fs::read_dir).flatten().flatten() {
        if folder.path().is_dir() {
            tar.append_dir_all(Path::new(FILES).join(folder.file_name()), folder.path())?;
        }
    }

    tar.into_inner()?.finish()?;

    Ok(())
}

fn unpack(archive: &Path, into: &Path) -> std::io::Result<()> {
    tar::Archive::new(GzDecoder::new(File::open(archive)?)).unpack(into)
}

/// Puts the folders a backup holds in the place of those that are there. A folder the backup
/// doesn't have stays as it is.
fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
    if !from.is_dir() {
        return Ok(());
    }

    if from.file_name().is_some_and(|name| name == CONTENT) {
        let _ = std::fs::remove_dir_all(to);

        return copy(from, to);
    }

    for folder in std::fs::read_dir(from)?.flatten() {
        let target = to.join(folder.file_name());
        let _ = std::fs::remove_dir_all(&target);

        copy(&folder.path(), &target)?;
    }

    Ok(())
}

/// Copies a folder with everything in it. Unlike a rename, this works across disks.
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;

    for item in std::fs::read_dir(from)?.flatten() {
        let target = to.join(item.file_name());

        if item.path().is_dir() {
            copy(&item.path(), &target)?;
        } else {
            std::fs::copy(item.path(), target)?;
        }
    }

    Ok(())
}
