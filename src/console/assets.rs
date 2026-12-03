use laravel::console::{Console, command};
use laravel::storage;
use laravel::stream::TryStreamExt;
use serde_json::Value;

use crate::assets::{Container, MAIN};
use crate::content::{Collection, Field, FieldType};
use crate::images;
use crate::models::{Asset, AssetFolder, Entry};

/// The largest picture file that's read to learn its size.
const MEASURED_UP_TO: u64 = 256 * 1024 * 1024;

/// Add the files in the containers' folders that the asset library doesn't know yet.
#[command("assets:import")]
async fn import_assets(console: &mut Console) -> laravel::Result<()> {
    let mut added = 0;

    for container in Container::all().await? {
        let disk = storage::disk(&container.disk)?;
        let paths: Vec<String> = disk.all_files(&container.path).try_collect().await?;

        for path in paths {
            let known = Asset::query()
                .filter(Asset::container.eq(&container.handle))
                .filter(Asset::path.eq(&path))
                .exists()
                .await?;

            if known {
                continue;
            }

            // A file in a subfolder on the disk starts out in the folder of the same name.
            let inside = path.strip_prefix(&container.path).unwrap_or(&path).trim_matches('/');
            let (folder, name) = inside.rsplit_once('/').unwrap_or(("", inside));
            let mime = disk.mime_type(&path).await?;
            let dimensions = match mime.as_deref() {
                Some(mime) if mime.starts_with("image/") => measure(&disk, &path).await,
                _ => None,
            };

            AssetFolder::ensure(&container.handle, folder).await?;

            Asset::create()
                .container(&container.handle)
                .folder(folder)
                .path(&path)
                .name(name)
                .mime(mime.as_deref().unwrap_or("application/octet-stream"))
                .size(i64::try_from(disk.size(&path).await?).unwrap_or(i64::MAX))
                .width(dimensions.map(|(width, _)| width))
                .height(dimensions.map(|(_, height)| height))
                .await?;

            added += 1;
        }
    }

    console.info(format!("{added} file(s) added to the asset library."));

    let measured = measure_pictures().await?;

    if measured > 0 {
        console.info(format!("{measured} picture(s) measured."));
    }

    let linked = link_entries().await?;

    if linked > 0 {
        console.info(format!("{linked} entries now point to their pictures in the library."));
    }

    Ok(())
}

/// Entries saved before the asset library existed hold a picture's path. This points them to the
/// asset instead, and answers how many entries changed.
async fn link_entries() -> laravel::Result<usize> {
    let assets = Asset::query().filter(Asset::container.eq(MAIN)).get().await?;
    let mut changed = 0;

    for collection in Collection::all().await? {
        let fields: Vec<&Field> = collection.all_fields().collect();

        for mut entry in Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .get()
            .await?
        {
            let mut data = entry.data.clone();

            if link(&fields, &mut data, &assets) {
                entry.update().data(data).await?;
                changed += 1;
            }
        }
    }

    Ok(changed)
}

fn link(fields: &[&Field], data: &mut Value, assets: &[Asset]) -> bool {
    let mut changed = false;

    for field in fields {
        let Some(stored) = data.get_mut(&field.handle) else {
            continue;
        };

        match field.kind {
            FieldType::Image => {
                let asset = stored
                    .as_str()
                    .and_then(|path| assets.iter().find(|asset| asset.path == path));

                if let Some(asset) = asset {
                    *stored = Value::from(asset.id);
                    changed = true;
                }
            }
            FieldType::Group => {
                let fields: Vec<&Field> = field.fields.iter().collect();

                for row in stored.as_array_mut().into_iter().flatten() {
                    changed |= link(&fields, row, assets);
                }
            }
            FieldType::Blocks => {
                for block in stored.as_array_mut().into_iter().flatten() {
                    let set = block.as_object().and_then(|block| field.set_of(block));
                    let fields: Vec<&Field> = set.iter().flat_map(|set| set.fields.iter()).collect();

                    changed |= link(&fields, block, assets);
                }
            }
            _ => {}
        }
    }

    changed
}

/// A picture's width and height, if its file can be read as one.
async fn measure(disk: &storage::Disk, path: &str) -> Option<(i32, i32)> {
    let picture = disk.get_with_limit(path, MEASURED_UP_TO).await.ok()?;
    let (width, height) = images::dimensions(&picture)?;

    Some((i32::try_from(width).ok()?, i32::try_from(height).ok()?))
}

/// Pictures stored before sizes were kept get theirs here. Answers how many were measured.
async fn measure_pictures() -> laravel::Result<u64> {
    let containers = Container::all().await?;
    let pictures = Asset::query()
        .filter(Asset::mime.like("image/%"))
        .filter(Asset::width.is_null())
        .get()
        .await?;
    let mut measured = 0;

    for mut picture in pictures {
        if picture.measure(&containers).await? {
            measured += 1;
        }
    }

    Ok(measured)
}
