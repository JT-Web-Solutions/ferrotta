use laravel::inertia::{self, Page, props};

/// Shows the license the application is published under.
pub async fn show() -> Page {
    let path = laravel::config().app.base_path.join("LICENSE.md");

    inertia::render(
        "Admin/Settings/License",
        props! {
            version => env!("CARGO_PKG_VERSION"),
            // An installation without the file still says which version it runs.
            license => tokio::fs::read_to_string(path).await.ok(),
        },
    )
}
