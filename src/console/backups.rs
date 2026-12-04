use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::backups;

/// Write a backup of the database, the content folder, and the uploaded files.
#[command("backup:create")]
async fn create_backup(
    /// Leave out the uploaded files, which makes the backup much smaller.
    #[arg(long)]
    without_files: bool,
    /// Delete all but this many of the newest backups afterwards.
    #[arg(long, value_name = "COUNT")]
    keep: Option<usize>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let backup = backups::create(!without_files).await?;

    console.success(format!("Backup written to `{}`.", backup.display()));

    if let Some(disk) = backups::disk() {
        match backups::send(&backup).await {
            Ok(_) => console.info(format!("A copy was sent to the `{disk}` disk.")),
            Err(error) => {
                console.error(format!("The copy couldn't be sent to the `{disk}` disk: {error}"));

                return Ok(1);
            }
        }
    }

    if let Some(keep) = keep {
        let deleted = backups::prune(keep.max(1)).await?;

        if deleted > 0 {
            console.info(format!("Older backups deleted: {deleted}."));
        }
    }

    Ok(0)
}

/// List the backups there are, the newest first.
#[command("backup:list")]
async fn list_backups(console: &mut Console) -> laravel::Result<u8> {
    let backups = backups::all()?;

    if backups.is_empty() {
        console.info(format!("No backups in `{}` yet.", backups::folder().display()));
    }

    for backup in backups {
        let megabytes = std::fs::metadata(&backup)?.len() as f64 / 1_048_576.0;

        console.line(format!("{}  {megabytes:.1} MB", backup.display()));
    }

    Ok(0)
}

/// Put back what a backup holds, in place of what's there now.
#[command("backup:restore")]
async fn restore_backup(
    /// The backup's file. Without one, the newest backup.
    #[arg(value_name = "FILE")]
    file: Option<PathBuf>,
    /// Don't ask before replacing what's there.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(backup) = file.or(backups::all()?.into_iter().next()) else {
        console.error("There is no backup to restore.");

        return Ok(1);
    };

    if !backup.is_file() {
        console.error(format!("`{}` doesn't exist.", backup.display()));

        return Ok(1);
    }

    let question = format!(
        "Replace the database, the content folder, and the uploaded files with those of `{}`?",
        backup.display()
    );

    if !force && !console.confirm(question).default(false).await? {
        console.info("Nothing was changed.");

        return Ok(1);
    }

    backups::restore(&backup).await?;

    console.success("The backup was restored. Restart the server and the queue worker now.");

    Ok(0)
}
