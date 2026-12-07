use laravel::console::{Console, command};
use laravel::model::create;
use laravel::process;

use crate::models::{Entry, User};
use crate::settings::Settings;
use crate::{roles, search, starter};

/// Set up a fresh installation: the application key, the database, and the first administrator.
/// Running it again on an installation that's set up changes nothing but the database's tables.
#[command("ferrotta:install")]
async fn install(console: &mut Console) -> laravel::Result<u8> {
    // Each step runs as the application itself would from a terminal, so it reads what the
    // step before wrote.
    let application = std::env::current_exe()?;
    let run = async |arguments: &[&str]| {
        let command = std::iter::once(application.clone().into_os_string()).chain(arguments.iter().map(Into::into));

        process::run(command).await?.ensure_successful()?;

        Ok::<(), laravel::Error>(())
    };

    if laravel::config().app.key.as_deref().is_none_or(str::is_empty) {
        run(&["key:generate"]).await?;
        console.success("Application key generated.");
    }

    run(&["migrate", "--force"]).await?;
    console.success("Database is up to date.");

    if User::query().exists().await? {
        console.info("There are users already, so none was created.");
    } else {
        console.line("Create the administrator who signs in first:");

        let name = console.ask("Name").required(true).await?;
        let email = console.ask("Email address").required(true).await?;
        let password = console.password("Password").required(true).await?;

        create!(User {
            name: name.trim(),
            email: email.trim().to_lowercase(),
            email_verified_at: laravel::now(),
            role: roles::ADMIN,
            password: &password,
        })
        .await?;

        console.success(format!("User `{}` created.", name.trim()));

        let language = console
            .choice("Language of the admin and the website", ["English", "Deutsch"])
            .default("English")
            .await?;

        Settings::use_language(if language == "Deutsch" { "de" } else { "en" }).await?;
    }

    if !Entry::query().exists().await?
        && console
            .confirm("Start with a small example website? It has a few pages and two menus you can change or delete.")
            .default(false)
            .await?
    {
        if starter::create().await? {
            console.success("Example website created.");
        } else {
            console.warn("The example website wasn't created, because there is no `pages` collection.");
        }
    }

    search::rebuild().await?;
    console.success("ferrotta is installed. Start it, then sign in at /admin.");

    Ok(0)
}
