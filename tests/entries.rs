use app::models::{Entry, User};
use laravel::testing::prelude::*;
use serde_json::json;

const ENTRIES: &str = "/admin/collections/articles/entries";

#[laravel::test]
async fn entries_of_a_collection_are_listed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    Entry::factory()
        .state(|entry, _| entry.collection("articles").title("First article"))
        .create()
        .await?;
    Entry::factory()
        .state(|entry, _| entry.collection("pages").title("A page"))
        .create()
        .await?;

    app.get(ENTRIES)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Entries/Index")
        .equals("collection.handle", "articles")
        .equals("entries.total", 1)
        .equals("entries.data.0.title", "First article");

    Ok(())
}

#[laravel::test]
async fn entries_can_be_searched_by_title_and_slug(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (title, slug) in [
        ("Summer sale", "summer"),
        ("Opening hours", "hours"),
        ("Contact", "winter-sale"),
    ] {
        Entry::factory()
            .state(move |entry, _| entry.collection("articles").title(title).slug(slug))
            .create()
            .await?;
    }

    app.get(format!("{ENTRIES}?search=sale"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("search", "sale")
        .equals("entries.total", 2);

    app.get(format!("{ENTRIES}?search=+"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.total", 3);

    Ok(())
}

#[laravel::test]
async fn entries_are_found_by_what_their_fields_hold(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("articles")
                .title("Opening hours")
                .slug("hours")
                .data(json!({ "body": "We bake fresh Sourdough every morning, long before the shop opens." }))
        })
        .create()
        .await?;
    Entry::factory()
        .state(|entry, _| entry.collection("articles").title("Sourdough").slug("bread"))
        .create()
        .await?;
    Entry::factory()
        .state(|entry, _| entry.collection("articles").title("Contact").slug("contact"))
        .create()
        .await?;

    app.get(format!("{ENTRIES}?search=sourdough&sort=title"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("words", json!(["sourdough"]))
        .equals("entries.total", 2)
        .equals("entries.data.0.title", "Opening hours")
        .equals(
            "entries.data.0.excerpt",
            "We bake fresh Sourdough every morning, long before the shop opens.",
        )
        // An entry that's found by its title needs no excerpt to say why.
        .equals("entries.data.1.title", "Sourdough")
        .equals("entries.data.1.excerpt", json!(null));

    // Every word has to be there, in any order.
    app.get(format!("{ENTRIES}?search=morning+bake"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.total", 1);
    app.get(format!("{ENTRIES}?search=morning+pizza"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.total", 0);

    Ok(())
}

#[laravel::test]
async fn the_list_is_narrowed_down_by_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (title, published, scheduled) in [("Live", true, false), ("Idea", false, false), ("Soon", false, true)] {
        Entry::factory()
            .state(move |entry, _| {
                entry
                    .collection("articles")
                    .title(title)
                    .published(published)
                    .publish_at(scheduled.then(|| laravel::now().plus(3.days())))
            })
            .create()
            .await?;
    }

    for (status, title) in [("published", "Live"), ("draft", "Idea"), ("scheduled", "Soon")] {
        app.get(format!("{ENTRIES}?status={status}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("status", status)
            .equals("entries.total", 1)
            .equals("entries.data.0.title", title);
    }

    // A status that doesn't exist narrows nothing down, and the search works within a status.
    app.get(format!("{ENTRIES}?status=everything"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("status", json!(null))
        .equals("entries.total", 3);
    app.get(format!("{ENTRIES}?status=draft&search=live"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.total", 0);

    Ok(())
}

#[laravel::test]
async fn an_entry_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(ENTRIES)
        .acting_as(&user)
        .json(json!({
            "title": "Größer & besser: ferrotta 1.0",
            "slug": "",
            "published": true,
            "data": {
                "subtitle": "A release",
                "body": "## Hello",
                "featured": true,
                "published_on": "2026-10-05",
                "category": "news",
                "unknown": "dropped",
            },
        }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "entries.created");

    let entry = Entry::query().first().await?.unwrap();

    assert_eq!(entry.collection, "articles");
    assert_eq!(entry.slug, "grosser-besser-ferrotta-10");
    assert!(entry.published);
    assert_eq!(
        entry.data,
        json!({
            "subtitle": "A release",
            "body": "## Hello",
            "featured": true,
            "published_on": "2026-10-05",
            "category": "news",
            // The fields for search engines come with every collection that has pages.
            "meta_title": "",
            "meta_description": "",
            "og_image": null,
            "noindex": false,
        })
    );

    app.get(format!("{ENTRIES}/{}/edit", entry.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Entries/Edit")
        .equals("entry.title", "Größer & besser: ferrotta 1.0")
        .equals("entry.data.category", "news");

    Ok(())
}

#[laravel::test]
async fn invalid_entries_are_rejected_with_translatable_messages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(ENTRIES)
        .acting_as(&user)
        .form([
            ("title", ""),
            ("slug", "Not A Slug"),
            ("data[published_on]", "soon"),
            ("data[category]", "other"),
        ])
        .await
        .assert_invalid_messages(&[
            ("title", "validation.required"),
            ("slug", "validation.slug"),
            ("data.body", "validation.required"),
            ("data.published_on", "validation.date"),
            ("data.category", "validation.option"),
        ]);

    app.assert_database_empty("entries").await;

    Ok(())
}

#[laravel::test]
async fn slugs_are_unique_within_a_collection(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    Entry::factory()
        .state(|entry, _| entry.collection("articles").slug("hello"))
        .create()
        .await?;

    app.post(ENTRIES)
        .acting_as(&user)
        .form([("title", "Hello"), ("data[body]", "Text")])
        .await
        .assert_invalid_messages(&[("slug", "validation.slug_taken")]);

    app.post("/admin/collections/pages/entries")
        .acting_as(&user)
        .form([("title", "Hello")])
        .await
        .assert_session_has("status", "entries.created");

    Ok(())
}

#[laravel::test]
async fn an_entry_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let entry = Entry::factory()
        .state(|entry, _| entry.collection("articles").slug("hello").published(true))
        .create()
        .await?;

    app.put(format!("{ENTRIES}/{}", entry.id))
        .acting_as(&user)
        .form([("title", "Changed"), ("slug", "hello"), ("data[body]", "New text")])
        .await
        .assert_session_has("status", "entries.updated");

    let entry = entry.fresh().await?.unwrap();

    assert_eq!(entry.title, "Changed");
    assert_eq!(entry.slug, "hello");
    assert!(!entry.published);
    assert_eq!(entry.data["body"], "New text");
    assert_eq!(entry.data["featured"], false);

    Ok(())
}

#[laravel::test]
async fn an_entry_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let entry = Entry::factory()
        .state(|entry, _| entry.collection("articles"))
        .create()
        .await?;

    app.delete(format!("{ENTRIES}/{}", entry.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(ENTRIES)
        .assert_session_has("status", "entries.deleted");

    app.assert_database_empty("entries").await;

    Ok(())
}

#[laravel::test]
async fn entries_are_only_reachable_through_their_own_collection(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let entry = Entry::factory()
        .state(|entry, _| entry.collection("pages"))
        .create()
        .await?;

    app.get(format!("{ENTRIES}/{}/edit", entry.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.delete(format!("{ENTRIES}/{}", entry.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_database_count("entries", 1).await;

    Ok(())
}

#[laravel::test]
async fn entries_can_be_sorted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (title, slug) in [("Banana", "c"), ("Apple", "b"), ("Cherry", "a")] {
        Entry::factory()
            .state(move |entry, _| entry.collection("articles").title(title).slug(slug))
            .create()
            .await?;
    }

    for (sort, first, named) in [
        ("slug", "Cherry", "slug"),
        ("-slug", "Banana", "-slug"),
        ("-title", "Cherry", "-title"),
        ("created_at", "Banana", "created_at"),
        // An order the list doesn't know is the usual one.
        ("password", "Cherry", "-updated_at"),
    ] {
        app.get(format!("{ENTRIES}?sort={sort}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("sort", named)
            .equals("entries.data.0.title", first);
    }

    Ok(())
}
