use app::models::User;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

const TEXTS: &str = "/admin/generated-texts";

/// An application that's told about an AI service, with a website in German.
fn app_with_ai() -> Application {
    app::testing::configure()
        .with_env("AI_API_URL", "https://ai.example/v1/")
        .with_env("AI_API_KEY", "a-key")
        .with_env("AI_MODEL", "a-model")
        .with_env("SITE_LOCALE", "de")
        .create()
}

fn answer(text: &str) -> serde_json::Value {
    json!({ "choices": [{ "message": { "content": text } }] })
}

#[laravel::test(app = app_with_ai)]
async fn a_text_is_written_for_a_field(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("https://ai.example/*", answer(" „Frische Brötchen,\njeden Morgen“ "))
        .prevent_stray_requests();
    let user = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("ai", true);

    app.post(TEXTS)
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({
            "about": "Unsere Bäckerei backt jeden Morgen frisch",
            "kind": "text",
            "field": "Teaser",
            "title": "Über uns",
        }))
        .await
        .assert_ok()
        .assert_json_path("text", "Frische Brötchen, jeden Morgen");

    http.assert_sent(|request| {
        let messages = &request.data()["messages"];
        let task = messages[1]["content"].as_str().unwrap_or_default();

        request.url() == "https://ai.example/v1/chat/completions"
            && request.has_header("authorization", "Bearer a-key")
            && request.data()["model"] == "a-model"
            && messages[0]["content"]
                .as_str()
                .is_some_and(|told| told.contains("German"))
            && task.contains("Unsere Bäckerei backt jeden Morgen frisch")
            && task.contains("Teaser")
            && task.contains("Über uns")
    });

    Ok(())
}

#[laravel::test(app = app_with_ai)]
async fn rich_text_arrives_as_harmless_formatting(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "https://ai.example/*",
            answer("```html\n<h2>Frisch</h2><p onclick=\"x()\">Jeden <strong>Morgen</strong>.</p><script>x()</script>\n```"),
        )
        .prevent_stray_requests();
    let user = User::factory().create().await?;

    app.post(TEXTS)
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({ "about": "Frische Brötchen", "kind": "richtext" }))
        .await
        .assert_ok()
        .assert_json_path("text", "<h2>Frisch</h2><p>Jeden <strong>Morgen</strong>.</p>");

    http.assert_sent(|request| {
        request.data()["messages"][0]["content"]
            .as_str()
            .is_some_and(|told| told.contains("HTML"))
    });

    Ok(())
}

#[laravel::test(app = app_with_ai)]
async fn a_service_that_fails_is_reported(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "https://ai.example/*",
            client::response().status(401).json(json!({ "error": "no" })),
        )
        .prevent_stray_requests();
    let user = User::factory().create().await?;

    app.post(TEXTS)
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({ "about": "Frische Brötchen", "kind": "markdown" }))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.about.0", "ai.write.unauthorized");

    Ok(())
}

#[laravel::test(app = app_with_ai)]
async fn the_service_is_only_asked_for_what_a_field_takes(app: Application) -> laravel::Result<()> {
    let _http = client::fake().prevent_stray_requests();
    let user = User::factory().create().await?;
    let onlooker = User::factory().state(|user, _| user.role("gone")).create().await?;

    app.post(TEXTS)
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({ "about": "", "kind": "text" }))
        .await
        .assert_unprocessable();

    app.post(TEXTS)
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({ "about": "Frische Brötchen", "kind": "date" }))
        .await
        .assert_unprocessable();

    app.post(TEXTS)
        .acting_as(&onlooker)
        .header("accept", "application/json")
        .json(json!({ "about": "Frische Brötchen", "kind": "text" }))
        .await
        .assert_forbidden();

    app.post(TEXTS)
        .header("accept", "application/json")
        .json(json!({ "about": "Frische Brötchen", "kind": "text" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn nothing_is_written_without_a_service(app: Application) -> laravel::Result<()> {
    let _http = client::fake().prevent_stray_requests();
    let user = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("ai", false);

    app.post(TEXTS)
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({ "about": "Frische Brötchen", "kind": "text" }))
        .await
        .assert_not_found();

    Ok(())
}
