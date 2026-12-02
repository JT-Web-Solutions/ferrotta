use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::http::client;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::assets::Container;
use crate::config::services::{Ai, Site};
use crate::images::Format;
use crate::models::Asset;

/// The width of the copy the AI service gets to see, in pixels. Enough to read a poster, and far
/// cheaper to send than a photo from a camera.
const SHOWN_WIDTH: u32 = 1024;

/// What's said when the service answered, but with nothing that can be used.
const FAILED: &str = "assets.alt.suggest.failed";

/// The longest description that's kept, like one typed by hand.
const MAX_LENGTH: usize = 255;

/// Asks the AI service what a picture shows. The answer is a suggestion: it's shown in the
/// description's field and kept only once the editor saves.
pub async fn store(Params(asset): Params<i64>) -> laravel::Result<Json<Value>> {
    let config = laravel::config();
    let ai = config.section::<Ai>();

    if !ai.is_set_up() {
        laravel::abort!(404);
    }

    let asset = Asset::find(asset).await?.or_abort(404)?;
    let mut copy = asset.variant().or_abort(404)?;
    let container = Container::find(&asset.container).await?.or_abort(404)?;
    let picture = storage::disk(&container.disk)?
        .get_with_limit(&asset.path, u64::MAX)
        .await?;

    copy.width = Some(SHOWN_WIDTH);
    copy.format = Format::Jpeg;

    let copy = tokio::task::spawn_blocking(move || copy.render(&picture))
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))??;

    match describe(ai, &copy).await {
        Ok(alt) => Ok(Json(json!({ "alt": alt }))),
        Err(problem) => {
            let mut invalid = InvalidInput::new();
            invalid.add("alt", problem);

            Err(invalid.into())
        }
    }
}

/// Sends the picture to the service's chat API and reads the description from its answer.
async fn describe(ai: &Ai, picture: &[u8]) -> Result<String, &'static str> {
    let language = match laravel::config().section::<Site>().locale.as_str() {
        "de" => "German".to_owned(),
        "en" => "English".to_owned(),
        other => format!("the language with the code `{other}`"),
    };
    let task = format!(
        "Describe this picture in {language} for visitors of a website who can't see it. \
         Write one sentence of at most 150 characters. Don't open with words like \"Picture of\". \
         Mention text that's visible in the picture if it matters. Answer with the description only."
    );

    // Only what every OpenAI-compatible service understands is sent, so that any of them answers.
    let mut request = client::post(format!("{}/chat/completions", ai.url.trim().trim_end_matches('/')))
        .timeout(ai.timeout.max(1).seconds())
        .json(json!({
            "model": ai.model.trim(),
            "messages": [{
                "role": "user",
                "content": [
                    { "type": "text", "text": task },
                    { "type": "image_url", "image_url": {
                        "url": format!("data:image/jpeg;base64,{}", STANDARD.encode(picture)),
                    } },
                ],
            }],
        }));

    if let Some(key) = ai.key.as_deref().map(str::trim).filter(|key| !key.is_empty()) {
        request = request.token(key);
    }

    let response = match request.await {
        Ok(response) if response.successful() => response,
        Ok(response) => {
            tracing::warn!(status = %response.status(), answer = %response.text(), "The AI service turned the picture down");

            return Err(match response.status().as_u16() {
                401 | 403 => "assets.alt.suggest.unauthorized",
                429 => "assets.alt.suggest.busy",
                _ => "assets.alt.suggest.rejected",
            });
        }
        Err(error) => {
            tracing::warn!(%error, "The AI service couldn't be reached");

            return Err("assets.alt.suggest.unreachable");
        }
    };

    let answer: Value = response.json().map_err(|_| FAILED)?;
    let content = &answer["choices"][0]["message"]["content"];

    // Most services answer with text; some split it into parts.
    let text = match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join(" "),
        _ => return Err(FAILED),
    };

    tidy(&text).ok_or(FAILED)
}

/// A description as it's kept: one line, without the quotes some models wrap it in.
fn tidy(text: &str) -> Option<String> {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let line = line.trim_matches(|c: char| matches!(c, '"' | '\'' | '„' | '“' | '”' | '«' | '»') || c.is_whitespace());
    let line: String = line.chars().take(MAX_LENGTH).collect();

    (!line.is_empty()).then_some(line)
}

#[cfg(test)]
mod tests {
    use super::tidy;

    #[test]
    fn a_description_is_one_plain_line() {
        assert_eq!(tidy(" „Ein roter\nBallon.“ ").as_deref(), Some("Ein roter Ballon."));
        assert_eq!(tidy("\"\"  "), None);
        assert_eq!(tidy(&"x".repeat(400)).map(|line| line.len()), Some(255));
    }
}
