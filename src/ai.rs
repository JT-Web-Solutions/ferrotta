//! The AI service the installation names: any service that speaks OpenAI's chat API.

use laravel::http::client;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::Ai;

/// Why the service gave no answer that can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The service didn't accept the key.
    Unauthorized,
    /// The service is busy, or the account's limit is reached.
    Busy,
    /// The service turned the request down for another reason.
    Rejected,
    /// The service didn't answer in time, or not at all.
    Unreachable,
    /// The service answered, but with nothing that can be used.
    Empty,
}

/// Sends messages to the service's chat API and reads the text of its answer.
pub async fn ask(ai: &Ai, messages: Value) -> Result<String, Problem> {
    // Only what every OpenAI-compatible service understands is sent, so that any of them answers.
    let mut request = client::post(format!("{}/chat/completions", ai.url.trim().trim_end_matches('/')))
        .timeout(ai.timeout.max(1).seconds())
        .json(json!({ "model": ai.model.trim(), "messages": messages }));

    if let Some(key) = ai.key.as_deref().map(str::trim).filter(|key| !key.is_empty()) {
        request = request.token(key);
    }

    let response = match request.await {
        Ok(response) if response.successful() => response,
        Ok(response) => {
            tracing::warn!(status = %response.status(), answer = %response.text(), "The AI service turned the request down");

            return Err(match response.status().as_u16() {
                401 | 403 => Problem::Unauthorized,
                429 => Problem::Busy,
                _ => Problem::Rejected,
            });
        }
        Err(error) => {
            tracing::warn!(%error, "The AI service couldn't be reached");

            return Err(Problem::Unreachable);
        }
    };

    let answer: Value = response.json().map_err(|_| Problem::Empty)?;

    // Most services answer with text; some split it into parts.
    match &answer["choices"][0]["message"]["content"] {
        Value::String(text) => Ok(text.clone()),
        Value::Array(parts) => Ok(parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join(" ")),
        _ => Err(Problem::Empty),
    }
}

/// A language as a model is told to write in it, from a tag such as `de` or `en-GB`.
pub fn language(tag: &str) -> String {
    match tag.split(['-', '_']).next().unwrap_or_default() {
        "de" => "German".to_owned(),
        "en" => "English".to_owned(),
        _ => format!("the language with the code `{tag}`"),
    }
}
