use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::images::{self, Format, Variant};
use app::jobs::WarmPicture;
use app::models::{Asset, Entry, User};
use laravel::http::client::Attachment;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::view::minijinja::{Environment, context};
use serde_json::json;

/// An application whose only collection has an image field and pages on the site.
fn app_with_pictures() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    // A folder for each test, since warming tests save the cache settings into it.
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "image-variants-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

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
    variant.format = Format::Webp;

    assert_eq!(variant.focus, (10, 90));

    app.get("/stories/photo")
        .await
        .assert_ok()
        .assert_see(&variant.url(photo.id)?);

    let drawn = app::pages::draw("/stories/photo", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entry/cover/width"), Some(&json!(3000)));
    assert_eq!(drawn.data.pointer("/entry/cover/focus"), Some(&json!("10% 90%")));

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
    app.get("/stories/cropped").await.assert_ok().assert_see("c32_0_32_24-");

    let drawn = app::pages::draw("/stories/cropped", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entry/cover/width"), Some(&json!(32)));
    assert_eq!(drawn.data.pointer("/entry/cover/height"), Some(&json!(24)));

    // The whole picture is no crop at all.
    save("0,0,64,48").await.assert_session_has("status", "assets.updated");
    assert_eq!(Asset::find(id).await?.unwrap().crop(), None);
    kept.assert_missing(&path).await;

    Ok(())
}

/// The value of an image field as templates get it.
#[derive(Clone, serde::Serialize)]
struct Shown {
    id: i64,
    url: &'static str,
    r#type: &'static str,
    alt: &'static str,
    width: Option<u32>,
    height: Option<u32>,
    crop: Option<[u32; 4]>,
    focus_x: u8,
    focus_y: u8,
}

/// Renders a line of a template the way the site's templates see a picture.
fn rendered(template: &str, picture: Option<Shown>) -> String {
    let mut environment = Environment::new();

    environment.add_function("srcset", images::srcset_for_template);
    environment.add_function("picture", images::tag_for_template);

    environment.render_str(template, context! { photo => picture }).unwrap()
}

#[laravel::test(app = app_with_pictures)]
async fn the_stock_page_offers_a_copy_for_every_screen(app: Application) -> laravel::Result<()> {
    let photo = Asset::factory()
        .state(|asset, _| {
            asset
                .width(Some(3000))
                .height(Some(2000))
                .alt(Some("A \"red\" balloon".to_owned()))
        })
        .create()
        .await?;

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("stories")
                .slug("photo")
                .published(true)
                .data(json!({ "cover": photo.id }))
        })
        .create()
        .await?;

    let page = app.get("/stories/photo").await;

    page.assert_ok();

    for part in [
        "/w320-f50x50-q82.webp 320w",
        "/w1600-f50x50-q82.webp 1600w",
        "width=\"1600\" height=\"1067\"",
        "alt=\"A &quot;red&quot; balloon\"",
        "sizes=\"",
    ] {
        page.assert_see_html(part);
    }

    // The stock page never shows a picture wider than 1600 pixels.
    page.assert_dont_see("1920w");

    Ok(())
}

#[laravel::test]
async fn copies_fit_the_picture_and_the_shape_asked_for(_app: Application) -> laravel::Result<()> {
    let photo = Some(Shown {
        id: 7,
        url: "/storage/uploads/photo.jpg",
        r#type: "image/jpeg",
        alt: "A balloon",
        width: Some(1000),
        height: Some(1000),
        crop: Some([100, 0, 1000, 1000]),
        focus_x: 20,
        focus_y: 80,
    });

    // No copy is wider than the picture, and the picture's own width closes the list.
    let srcset = rendered("{{ srcset(photo) }}", photo.clone());
    let widths: Vec<&str> = srcset
        .split(", ")
        .map(|copy| copy.rsplit(' ').next().unwrap())
        .collect();

    assert_eq!(widths, ["320w", "480w", "640w", "800w", "1000w"]);
    assert!(srcset.contains("/c100_0_1000_1000-w320-f20x80-q82.webp 320w"));

    // A shape crops every copy, and a wide shape of a square picture is as wide as the picture.
    let wide = rendered(
        "{{ srcset(photo, ratio=\"2:1\", widths=[400, 3000], format=\"jpg\", quality=60) }}",
        photo.clone(),
    );

    assert!(wide.contains("-w400-h200-f20x80-q60.jpg 400w"));
    assert!(wide.contains("-w1000-h500-f20x80-q60.jpg 1000w"));
    assert!(!wide.contains("3000w"));

    // A tall shape can't be wider than the picture's height allows.
    let tall = rendered("{{ srcset(photo, ratio=\"1:2\") }}", photo.clone());

    assert!(tall.ends_with("-w500-h1000-f20x80-q82.webp 500w"));

    let tag = rendered(
        "{{ picture(photo, ratio=\"1:1\", width=600, sizes=\"50vw\", class=\"cover\") }}",
        photo,
    );

    assert!(tag.starts_with("<img src=\"/img/7/"));
    assert!(tag.contains("-w600-h600-f20x80-q82.webp 600w\" sizes=\"50vw\" width=\"600\" height=\"600\""));
    assert!(tag.ends_with("alt=\"A balloon\" class=\"cover\" loading=\"lazy\" decoding=\"async\">"));

    // An SVG has no copies, so its tag shows the file itself; no picture is no tag.
    let drawing = Some(Shown {
        id: 8,
        url: "/storage/uploads/drawing.svg",
        r#type: "image/svg+xml",
        alt: "",
        width: None,
        height: None,
        crop: None,
        focus_x: 50,
        focus_y: 50,
    });

    assert_eq!(rendered("{{ srcset(photo) }}", drawing.clone()), "");
    assert_eq!(
        rendered("{{ picture(photo) }}", drawing),
        "<img src=\"/storage/uploads/drawing.svg\" alt=\"\" loading=\"lazy\" decoding=\"async\">"
    );
    assert_eq!(rendered("{{ picture(photo) }}", None), "");

    Ok(())
}

#[laravel::test]
async fn a_variant_can_be_an_avif_file(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let _kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let asset = picture(&app, &user).await?;

    let mut variant = Variant::new(Format::Avif);
    variant.width = Some(32);

    assert_eq!(Variant::parse(&variant.name()), Some(variant));

    app.get(variant.url(asset.id)?)
        .await
        .assert_ok()
        .assert_header("content-type", "image/avif");

    Ok(())
}

#[laravel::test(app = app_with_pictures)]
async fn warming_can_make_the_copies_a_page_offers(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let asset = picture(&app, &user).await?;
    let asset_id = asset.id;

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("stories")
                .slug("photo")
                .published(true)
                .data(json!({ "cover": asset_id }))
        })
        .create()
        .await?;

    let queue = queue::fake();
    let cache = |pictures: bool| json!({ "enabled": true, "minutes": 30, "pictures": pictures });

    app.put("/admin/settings/cache")
        .acting_as(&user)
        .json(cache(false))
        .await
        .assert_session_has("status", "settings.cache.updated");
    app::pages::warm().await?;

    queue.assert_nothing_batched();

    app.put("/admin/settings/cache")
        .acting_as(&user)
        .json(cache(true))
        .await
        .assert_session_has("status", "settings.cache.updated");
    app::pages::warm().await?;

    // The picture is 64 pixels wide, so that's the one copy the page offers.
    let copy = "w64-f50x50-q82.webp";

    queue.assert_batched(|batch| {
        batch.jobs().len() == 1
            && batch
                .jobs()
                .get::<WarmPicture>(0)
                .is_some_and(|job| job.asset_id == asset_id && job.names == [copy])
    });

    app.job(WarmPicture {
        asset_id,
        names: vec![copy.to_owned()],
    })
    .await
    .assert_succeeded();

    assert!(kept.exists(&format!("{}/{copy}", images::folder(asset_id))).await?);

    // What's kept already isn't made again.
    app::pages::warm().await?;

    queue.assert_batch_count(1);

    // Without the fake the queue makes the copy right away, and the cache settings say how it went.
    drop(queue);
    kept.delete(&format!("{}/{copy}", images::folder(asset_id))).await?;
    app::pages::warm().await?;

    assert!(kept.exists(&format!("{}/{copy}", images::folder(asset_id))).await?);

    app.get("/admin/settings/cache")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("pictures.total", 1)
        .equals("pictures.done", 1)
        .equals("pictures.failed", 0)
        .satisfies("pictures.finished", |finished: Option<i64>| finished.is_some());

    Ok(())
}

#[laravel::test(app = app_with_pictures)]
async fn warming_again_stops_the_copies_still_waiting(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let _kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let asset = picture(&app, &user).await?;
    let asset_id = asset.id;

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("stories")
                .slug("photo")
                .published(true)
                .data(json!({ "cover": asset_id }))
        })
        .create()
        .await?;

    let queue = queue::fake();

    app.put("/admin/settings/cache")
        .acting_as(&user)
        .json(json!({ "enabled": true, "minutes": 30, "pictures": true }))
        .await
        .assert_session_has("status", "settings.cache.updated");
    app::pages::warm().await?;

    queue.assert_batch_count(1);

    app.get("/admin/settings/cache")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("pictures.cancelled", false)
        .equals("pictures.finished", serde_json::Value::Null);

    // A new warming would otherwise wait in the queue behind every copy of the last one.
    app.post("/admin/settings/cache/pages")
        .acting_as(&user)
        .await
        .assert_session_has("status", "settings.cache.warming");

    app.get("/admin/settings/cache")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("pictures.cancelled", true)
        .satisfies("pictures.finished", |finished: Option<i64>| finished.is_some());

    Ok(())
}

#[laravel::test]
async fn warming_leaves_out_wide_copies_and_addresses_not_signed(_app: Application) -> laravel::Result<()> {
    let copy = |width: u32| {
        let mut variant = Variant::new(Format::Webp);
        variant.width = Some(width);
        variant
    };
    let small = copy(640);
    let html = format!(
        r#"<img src="{}" srcset="{} 640w, {} 1920w"><img src="/img/7/0000000000000000/{}">"#,
        copy(1920).url(7)?,
        small.url(7)?,
        copy(1920).url(7)?,
        copy(320).name(),
    );

    assert_eq!(images::variants_in(&html), [(7, small.name())]);

    Ok(())
}

#[laravel::test]
async fn a_warmed_picture_that_was_deleted_is_left_alone(app: Application) -> laravel::Result<()> {
    let _kept = storage::fake("local")?;

    app.job(WarmPicture {
        asset_id: 404,
        names: vec!["w64-f50x50-q82.webp".to_owned()],
    })
    .await
    .assert_succeeded();

    Ok(())
}
