use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::ai::{self, Problem};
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

/// Sends the picture to the service and reads the description from its answer.
async fn describe(ai: &Ai, picture: &[u8]) -> Result<String, &'static str> {
    let language = ai::language(&laravel::config().section::<Site>().locale);
    let task = format!(
        "Describe this picture in {language} for visitors of a website who can't see it. \
         Write one sentence of at most 150 characters. Don't open with words like \"Picture of\". \
         Mention text that's visible in the picture if it matters. Answer with the description only."
    );
    let messages = json!([{
        "role": "user",
        "content": [
            { "type": "text", "text": task },
            { "type": "image_url", "image_url": {
                "url": format!("data:image/jpeg;base64,{}", STANDARD.encode(picture)),
            } },
        ],
    }]);

    let text = ai::ask(ai, messages).await.map_err(|problem| match problem {
        Problem::Unauthorized => "assets.alt.suggest.unauthorized",
        Problem::Busy => "assets.alt.suggest.busy",
        Problem::Rejected => "assets.alt.suggest.rejected",
        Problem::Unreachable => "assets.alt.suggest.unreachable",
        Problem::Empty => FAILED,
    })?;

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
