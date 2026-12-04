use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, User};
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use serde_json::json;

const ARTICLES: &str = "
title: Articles
route: /articles/{slug}
fields:
- handle: summary
  type: text
  required: true
- handle: featured
  type: toggle
- handle: stars
  type: number
";

/// An application whose content folder belongs to one test.
fn app_with_articles() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "imports-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        ("collections/articles.yaml", ARTICLES),
        ("roles/reader.yaml", "title: Reader\npermissions:\n  - assets.edit\n"),
    ] {
        let path = folder.join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, yaml).unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

const IMPORT: &str = "/admin/collections/articles/import";

fn csv(text: &str) -> Attachment {
    Attachment::from_data(text.as_bytes().to_vec(), "articles.csv")
}

#[laravel::test(app = app_with_articles)]
async fn a_csv_file_becomes_entries(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(IMPORT)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Entries/Import")
        .equals(
            "columns",
            // The fields for search engines come with every collection that has pages.
            json!([
                "title",
                "slug",
                "published",
                "summary",
                "featured",
                "stars",
                "meta_title",
                "meta_description",
                "og_image",
                "noindex"
            ]),
        )
        .equals("problems", json!([]));

    // A spreadsheet set to German separates by semicolon and starts the file with a mark.
    let file = "\u{feff}Title;Summary;Featured;Stars;Published;Slug\n\
                Baking bread;\"Flour; water, and time\";1;4,5;ja;\n\
                Sourdough;Slow;;;;starter\n\
                ;;;;;\n";

    app.post(IMPORT)
        .acting_as(&user)
        .attach("file", csv(file))
        .await
        .assert_redirect_to("/admin/collections/articles/entries")
        .assert_session_has("status", "imports.done");

    let entries = Entry::query().order_by(Entry::id.asc()).get().await?;

    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].title, "Baking bread");
    assert_eq!(entries[0].slug, "baking-bread");
    assert!(entries[0].published);
    assert_eq!(
        entries[0].data,
        json!({
            "summary": "Flour; water, and time",
            "featured": true,
            "stars": 4.5,
            "meta_title": "",
            "meta_description": "",
            "og_image": null,
            "noindex": false,
        })
    );
    assert_eq!(entries[1].slug, "starter");
    assert!(!entries[1].published);

    app.get("/articles/baking-bread").await.assert_ok();

    Ok(())
}

#[laravel::test(app = app_with_articles)]
async fn a_file_with_a_problem_imports_nothing(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let reader = User::factory().state(|user, _| user.role("reader")).create().await?;

    app.get(IMPORT).acting_as(&reader).await.assert_forbidden();

    let file = "title,summary,stars\n\
                Baking bread,Good,5\n\
                Baking bread,Again,3\n\
                ,Nameless,many\n";

    app.post(IMPORT)
        .acting_as(&user)
        .attach("file", csv(file))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Entries/Import")
        .equals(
            "problems",
            json!([
                { "line": 3, "column": "slug", "message": "validation.slug_taken" },
                { "line": 4, "column": "stars", "message": "validation.number" },
                { "line": 4, "column": "title", "message": "validation.required" },
            ]),
        );

    app.post(IMPORT)
        .acting_as(&user)
        .attach("file", csv("name,summary,colour\nBread,Good,brown\n"))
        .await
        .assert_inertia()
        .equals(
            "problems",
            json!([
                { "line": null, "column": "name", "message": "imports.column.unknown" },
                { "line": null, "column": "colour", "message": "imports.column.unknown" },
                { "line": null, "column": null, "message": "imports.column.title" },
            ]),
        );

    app.post(IMPORT)
        .acting_as(&user)
        .attach("file", csv("title,summary\n"))
        .await
        .assert_inertia()
        .equals(
            "problems",
            json!([{ "line": null, "column": null, "message": "imports.file.empty" }]),
        );

    assert_eq!(Entry::query().count().await?, 0);

    Ok(())
}
