//! Backups hold everything an installation can't get back from its code: the database, the
//! content folder, and the files that were uploaded to the server. Each is one `.tar.gz` file.

use std::fs::File;
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use laravel::db::sqlx::{AssertSqlSafe, Row, Sqlite};
use laravel::db::{self};
use laravel::prelude::Dates;
use laravel::storage::{self, Bytes};
use laravel::stream::Stream;
use tokio::io::AsyncReadExt;

use crate::config::services::{Backups, Content};

/// What the database is called inside a backup.
const DATABASE: &str = "database.sqlite";

/// The folder of the content structure inside a backup.
const CONTENT: &str = "content";

/// The folder of the uploaded files inside a backup.
const FILES: &str = "files";

const PREFIX: &str = "ferrotta-";
/// What backups were called before the application was renamed; those stay listed.
const FORMER_PREFIX: &str = "crust-";
const SUFFIX: &str = ".tar.gz";

/// The tables a restore in the running admin leaves alone: they belong to the installation as
/// it runs right now, such as who is signed in, and not to what a backup brings back.
const KEPT_TABLES: [&str; 4] = ["migrations", "sessions", "cache", "cache_locks"];

/// The folder backups are kept in.
/// Whether ferrotta can back up its database, which it can for SQLite's single file only. Other
/// databases are backed up by the service that runs them.
pub fn are_possible() -> bool {
    db::default_connection_for::<Sqlite>().is_ok()
}

fn ensure_possible() -> laravel::Result<()> {
    if are_possible() {
        return Ok(());
    }

    Err(laravel::Error::msg(
        "Backups work with an SQLite database only. Back up this database with the service that runs it.",
    ))
}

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
            path.file_name().and_then(|name| name.to_str()).is_some_and(|name| {
                (name.starts_with(PREFIX) || name.starts_with(FORMER_PREFIX)) && name.ends_with(SUFFIX)
            })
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
    ensure_possible()?;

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

/// The backup with this file name, if there is one. A name that isn't a backup's finds nothing,
/// so that no address can reach another file.
pub fn find(name: &str) -> laravel::Result<Option<PathBuf>> {
    Ok(all()?
        .into_iter()
        .find(|backup| backup.file_name().is_some_and(|file| file == name)))
}

/// Deletes all but the newest backups, here and where copies are kept, and says how many went.
pub async fn prune(keep: usize) -> laravel::Result<usize> {
    let outdated: Vec<PathBuf> = all()?.into_iter().skip(keep).collect();

    for backup in &outdated {
        delete(backup).await?;
    }

    Ok(outdated.len())
}

/// Deletes a backup, along with its copy on the disk backups are sent to.
pub async fn delete(backup: &Path) -> laravel::Result<()> {
    tokio::fs::remove_file(backup).await?;

    if let Some((disk, path)) = copy_of(backup) {
        // A copy that's gone already, or a disk that can't be reached, doesn't keep the backup here.
        if let Err(error) = storage::disk(&disk)?.delete(&path).await {
            tracing::warn!(%error, "A backup's copy couldn't be deleted");
        }
    }

    Ok(())
}

/// The disk backups are copied to, if one is set.
pub fn disk() -> Option<String> {
    laravel::config()
        .section::<Backups>()
        .disk
        .clone()
        .filter(|disk| !disk.trim().is_empty())
}

/// Where a backup's copy lives: the disk, and its place there.
fn copy_of(backup: &Path) -> Option<(String, String)> {
    let name = backup.file_name()?.to_str()?;
    let folder = laravel::config().section::<Backups>().disk_path.clone();

    Some((disk()?, format!("{}/{name}", folder.trim_matches('/'))))
}

/// Copies a backup to the disk backups are sent to, and says whether one is set.
pub async fn send(backup: &Path) -> laravel::Result<bool> {
    let Some((disk, path)) = copy_of(backup) else {
        return Ok(false);
    };

    storage::disk(&disk)?
        .write_stream(&path, chunks(backup.to_owned()))
        .await?;

    Ok(true)
}

/// A file's contents piece by piece, so that a large backup never has to fit into memory.
fn chunks(file: PathBuf) -> impl Stream<Item = std::io::Result<Bytes>> + Send + 'static {
    laravel::stream::try_stream! {
        let mut file = tokio::fs::File::open(file).await?;
        let mut piece = vec![0; 1024 * 1024];

        loop {
            let read = file.read(&mut piece).await?;

            if read == 0 {
                break;
            }

            yield Bytes::copy_from_slice(&piece[..read]);
        }
    }
}

/// Puts back what a backup holds: the database, the content folder, and the uploaded files if
/// the backup has them. What's there now is replaced. A running server keeps answering from the
/// database it opened, so it has to be restarted.
pub async fn restore(archive: &Path) -> laravel::Result<()> {
    ensure_possible()?;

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

/// Puts back what a backup holds while the server keeps running: the rows of the database, the
/// content folder, and the uploaded files if the backup has them.
///
/// The database's file stays the one that's open, and the backup's rows are copied into it in
/// one step that either happens as a whole or not at all. Who is signed in stays signed in.
pub async fn restore_live(archive: &Path) -> laravel::Result<()> {
    ensure_possible()?;

    let unpacked = folder().join(format!(".restore-{}", laravel::str::random(12)));
    let (content, files) = (content_folder(), files_folder());

    {
        let (archive, unpacked) = (archive.to_owned(), unpacked.clone());

        tokio::task::spawn_blocking(move || {
            std::fs::create_dir_all(&unpacked)?;
            unpack(&archive, &unpacked)
        })
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))??;
    }

    let restored = async {
        if !unpacked.join(DATABASE).is_file() {
            return Err(laravel::Error::msg("the file holds no database, so it's no backup"));
        }

        take_over(&unpacked.join(DATABASE)).await?;

        let unpacked = unpacked.clone();

        tokio::task::spawn_blocking(move || {
            replace(&unpacked.join(CONTENT), &content)?;
            replace(&unpacked.join(FILES), &files)
        })
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))??;

        Ok(())
    }
    .await;

    let _ = tokio::fs::remove_dir_all(&unpacked).await;

    restored
}

/// Replaces the rows of the open database with those of another database file. A table or a
/// column only one of the two has is left as it is, so a backup from before an update still fits.
async fn take_over(file: &Path) -> laravel::Result<()> {
    let connection = db::default_connection_for::<Sqlite>()?;
    let other = format!("restored_{}", laravel::str::random(8).to_lowercase());
    let file = file.to_string_lossy().into_owned();
    let names = |rows: Vec<<Sqlite as laravel::db::sqlx::Database>::Row>| -> Vec<String> {
        rows.iter()
            .filter_map(|row| row.try_get::<String, _>("name").ok())
            .filter(|name| is_plain(name))
            .collect()
    };

    let copied = connection
        .transaction(async |tx| {
            tx.query(AssertSqlSafe(format!("ATTACH DATABASE ? AS {other}")))
                .bind(file)
                .statement()
                .await?;
            // Rows that point at each other are replaced in any order, and checked at the end.
            tx.query("PRAGMA defer_foreign_keys = ON").statement().await?;

            let tables = names(
                tx.query(AssertSqlSafe(format!(
                    "SELECT name FROM {other}.sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'"
                )))
                .select()
                .await?,
            );

            for table in tables {
                if KEPT_TABLES.contains(&table.as_str()) {
                    continue;
                }

                let here = names(
                    tx.query("SELECT name FROM pragma_table_info(?, 'main')")
                        .bind(table.clone())
                        .select()
                        .await?,
                );
                let there = names(
                    tx.query("SELECT name FROM pragma_table_info(?, ?)")
                        .bind(table.clone())
                        .bind(other.clone())
                        .select()
                        .await?,
                );
                let columns: Vec<String> = there
                    .into_iter()
                    .filter(|column| here.contains(column))
                    .map(|column| format!("\"{column}\""))
                    .collect();

                if columns.is_empty() {
                    continue;
                }

                let columns = columns.join(", ");

                tx.query(AssertSqlSafe(format!("DELETE FROM main.\"{table}\"")))
                    .statement()
                    .await?;
                tx.query(AssertSqlSafe(format!(
                    "INSERT INTO main.\"{table}\" ({columns}) SELECT {columns} FROM {other}.\"{table}\""
                )))
                .statement()
                .await?;
            }

            Ok(())
        })
        .await;

    // Only the connection that opened the other database can let go of it. Where that isn't
    // this one, the database stays open there until the connection closes, which harms nothing.
    let _ = connection
        .query(AssertSqlSafe(format!("DETACH DATABASE {other}")))
        .statement()
        .await;

    copied
}

/// Whether a name can be written into a statement as it is.
fn is_plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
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
