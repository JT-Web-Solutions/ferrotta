use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::InvalidInput;

use crate::models::Accepted;
use crate::settings::{LOGO_DISK, Settings};

const FOLDER: &str = "branding";
const MAX_BYTES: u64 = 2 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct SaveLogo {
    #[validate(required.message("validation.required"))]
    file: UploadedFile,
}

pub async fn edit() -> laravel::Result<Page> {
    Ok(inertia::render("Admin/Settings/Logo", props! {}))
}

/// Replaces the logo with an uploaded picture.
pub async fn update(Valid(form): Valid<SaveLogo>) -> laravel::Result<Redirect> {
    let picture = if form.file.size() > MAX_BYTES {
        Err("validation.logo_too_large")
    } else {
        match Accepted::of(&form.file).await? {
            Some(accepted) if accepted.is_image() => Ok(accepted),
            _ => Err("validation.image"),
        }
    };

    let picture = match picture {
        Ok(picture) => picture,
        Err(problem) => {
            let mut errors = InvalidInput::new();
            errors.add("file", problem);

            return Err(errors.into());
        }
    };

    let path = match picture {
        Accepted::Typed(_) => form.file.store(FOLDER).disk(LOGO_DISK).await?,
        Accepted::Svg(cleaned) => {
            let path = format!("{FOLDER}/{}.svg", laravel::str::random(40));

            storage::disk(LOGO_DISK)?.put(&path, cleaned).await?;

            path
        }
    };

    let mut settings = Settings::load().await?;
    let replaced = settings.logo.replace(path);

    settings.save().await?;
    forget(replaced).await?;

    Ok(Redirect::back().with("status", "settings.logo.updated"))
}

/// Removes the logo, so the admin shows its name again.
pub async fn destroy() -> laravel::Result<Redirect> {
    let mut settings = Settings::load().await?;
    let removed = settings.logo.take();

    settings.save().await?;
    forget(removed).await?;

    Ok(Redirect::back().with("status", "settings.logo.removed"))
}

async fn forget(path: Option<String>) -> laravel::Result<()> {
    if let Some(path) = path {
        storage::disk(LOGO_DISK)?.delete(&path).await?;
    }

    Ok(())
}
