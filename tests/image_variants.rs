use std::path::PathBuf;

use app::images::{self, Format, Variant};
use app::models::{Asset, Entry, User};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose only collection has an image field and pages on the site.
fn app_with_pictures() -> Application {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("image-variants-{}", std::process::id()));

    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(
        folder.join("collections/stories.yaml"),
        "title: Stories\nroute: /stories/{slug}\nfields:\n  - handle: cover\n    type: image\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

/// Uploads a picture of 64 by 48 pixels and answers the asset it became.
async fn picture(app: &Application, user: &User) -> laravel::Result<Asset> {
    app.post("/admin/assets")
        .acting_as(user)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("photo.png", 64, 48))
        .await
        .assert_ok()
        .assert_json_path("width", 64)
        .assert_json_path("height", 48);

    Ok(Asset::query().first().await?.unwrap())
}

#[laravel::test]
async fn a_variant_is_made_once_and_kept(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let asset = picture(&app, &user).await?;

    let mut variant = asset.variant().unwrap();
    variant.width = Some(32);

    let url = variant.url(asset.id)?;
    let path = format!("{}/{}", images::folder(asset.id), variant.name());

    // Visitors aren't signed in, and neither is this request.
    app.get(&url)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header_contains("cache-control", "immutable");

    assert_eq!(images::dimensions(&kept.get(&path).await?), Some((32, 24)));

    app.get(&url).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_variant_is_cropped_and_converted(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let asset = picture(&app, &user).await?;

    let mut variant = Variant::new(Format::Jpeg);
    variant.width = Some(20);
    variant.height = Some(20);
    variant.focus = (0, 100);

    app.get(variant.url(asset.id)?)
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");

    let path = format!("{}/{}", images::folder(asset.id), variant.name());

    assert_eq!(images::dimensions(&kept.get(&path).await?), Some((20, 20)));

    Ok(())
}

#[laravel::test]
async fn only_signed_variants_are_served(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let _kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let asset = picture(&app, &user).await?;

    let mut variant = asset.variant().unwrap();
    variant.width = Some(32);

    let url = variant.url(asset.id)?;

    // Another size under the same signature is made up, not asked for by a template.
    app.get(url.replace("w32", "w33")).await.assert_not_found();
    app.get(format!("/img/{}/0000000000000000/{}", asset.id, variant.name()))
        .await
        .assert_not_found();
    app.get(format!("/img/{}/x/not-a-variant.png", asset.id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_focal_point_can_be_set(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let asset = picture(&app, &user).await?;

    let mut variant = asset.variant().unwrap();
    variant.width = Some(32);
    app.get(variant.url(asset.id)?).await.assert_ok();

    let path = format!("{}/{}", images::folder(asset.id), variant.name());
    kept.assert_exists(&path).await;

    app.put(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .header("x-inertia", "true")
        .json(json!({ "name": "photo.png", "focus_x": "150", "focus_y": "10" }))
        .await
        .assert_invalid_messages(&[("focus", "validation.invalid")]);

    app.put(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .json(json!({ "name": "photo.png", "focus_x": "20", "focus_y": "80" }))
        .await
        .assert_session_has("status", "assets.updated");

    let asset = Asset::find(asset.id).await?.unwrap();

    assert_eq!(asset.focus(), (20, 80));
    // Variants cropped around the old point are thrown away.
    kept.assert_missing(&path).await;

    app.get(format!("/admin/assets/{}/edit", asset.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("asset.focus_x", 20)
        .equals("asset.focus_y", 80);

    // A form without a focal point leaves it alone.
    app.put(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .json(json!({ "name": "photo.png" }))
        .await
        .assert_session_has("status", "assets.updated");

    assert_eq!(Asset::find(asset.id).await?.unwrap().focus(), (20, 80));

    Ok(())
}

#[laravel::test(app = app_with_pictures)]
async fn templates_ask_for_variants(app: Application) -> laravel::Result<()> {
    let photo = Asset::factory()
        .state(|asset, _| {
            asset
                .width(Some(3000))
                .height(Some(2000))
                .focus_x(Some(10))
                .focus_y(Some(90))
        })
        .create()
        .await?;
    let drawing = Asset::factory()
        .state(|asset, _| asset.mime("image/svg+xml").path("uploads/drawing.svg"))
        .create()
        .await?;

    for (slug, cover) in [("photo", photo.id), ("drawing", drawing.id)] {
        Entry::factory()
            .state(move |entry, _| {
                entry
                    .collection("stories")
                    .slug(slug)
                    .published(true)
                    .data(json!({ "cover": cover }))
            })
            .create()
            .await?;
    }

    let mut variant = photo.variant().unwrap();
    variant.width = Some(1600);

    assert_eq!(variant.focus, (10, 90));

    app.get("/stories/photo")
        .await
        .assert_ok()
        .assert_view_has("entry.cover.width", 3000)
        .assert_view_has("entry.cover.focus", "10% 90%")
        .assert_see(&variant.url(photo.id)?);

    // No variant can be made of an SVG, so the stock template shows the file itself.
    app.get("/stories/drawing")
        .await
        .assert_ok()
        .assert_see("uploads/drawing.svg")
        .assert_dont_see("/img/");

    Ok(())
}

#[laravel::test(app = app_with_pictures)]
async fn a_picture_can_be_cropped(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let asset = picture(&app, &user).await?;
    let id = asset.id;

    let save = |crop: &'static str| {
        app.put(format!("/admin/assets/{id}"))
            .acting_as(&user)
            .header("x-inertia", "true")
            .json(json!({ "name": "photo.png", "focus_x": "50", "focus_y": "50", "crop": crop }))
    };

    // The picture is 64 by 48 pixels, and a crop is a part of it.
    for crop in ["40,0,32,48", "0,0,0,10", "-1,0,10,10", "1,2,3", "a,b,c,d"] {
        save(crop)
            .await
            .assert_invalid_messages(&[("crop", "validation.invalid")]);
    }

    save("32,0,32,24").await.assert_session_has("status", "assets.updated");

    let asset = Asset::find(id).await?.unwrap();

    assert_eq!(asset.crop(), Some([32, 0, 32, 24]));
    assert_eq!(asset.shown_size(), Some((32, 24)));
    // The middle of the picture lies at the crop's lower left corner.
    assert_eq!(asset.shown_focus(), (0, 100));

    app.get(format!("/admin/assets/{id}/edit"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("asset.crop", json!([32, 0, 32, 24]))
        .equals("asset.croppable", true)
        // The admin keeps working with the whole picture.
        .equals("asset.width", 64);

    let mut variant = asset.variant().unwrap();
    variant.width = Some(16);

    app.get(variant.url(id)?).await.assert_ok();

    let path = format!("{}/{}", images::folder(id), variant.name());

    assert_eq!(images::dimensions(&kept.get(&path).await?), Some((16, 12)));

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("stories")
                .slug("cropped")
                .published(true)
                .data(json!({ "cover": id }))
        })
        .create()
        .await?;

    // Templates see the picture as it's shown: cropped.
    app.get("/stories/cropped")
        .await
        .assert_ok()
        .assert_view_has("entry.cover.width", 32)
        .assert_view_has("entry.cover.height", 24)
        .assert_see("c32_0_32_24-");

    // The whole picture is no crop at all.
    save("0,0,64,48").await.assert_session_has("status", "assets.updated");
    assert_eq!(Asset::find(id).await?.unwrap().crop(), None);
    kept.assert_missing(&path).await;

    Ok(())
}
