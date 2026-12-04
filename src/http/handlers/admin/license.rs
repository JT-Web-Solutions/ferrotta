use laravel::inertia::{self, Page, props};

/// Shows the license the application is published under.
pub async fn show() -> Page {
    let folder = &laravel::config().app.base_path;

    inertia::render(
        "Admin/Settings/License",
        props! {
            version => env!("CARGO_PKG_VERSION"),
            // An installation without the file still says which version it runs.
            license => tokio::fs::read_to_string(folder.join("LICENSE.md")).await.ok(),
            // The packages the application is built on, each under a license of its own.
            third_party => tokio::fs::read_to_string(folder.join("THIRD-PARTY-LICENSES.md")).await.ok(),
        },
    )
}
