use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::ai::{self, Problem};
use crate::config::services::Ai;
use crate::richtext;
use crate::websites::Workspace;

/// What's said when the service answered, but with nothing that can be used.
const FAILED: &str = "ai.write.failed";

/// The kind of field a text is written for, which decides how the text is formatted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Text,
    Textarea,
    Markdown,
    Richtext,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Brief {
    /// What the text is about, in the editor's words.
    #[validate(required, max_length(2000))]
    about: String,
    kind: Kind,
    /// The label of the field the text is for.
    #[validate(max_length(255))]
    field: Option<String>,
    /// The title of the entry the field belongs to.
    #[validate(max_length(255))]
    title: Option<String>,
}

/// Has the AI service write a text for a field. The answer is a draft: it's shown to the editor,
/// who decides whether it goes into the field.
pub async fn store(brief: ValidRequest<Brief>) -> laravel::Result<Json<Value>> {
    let config = laravel::config();
    let ai = config.section::<Ai>();

    if !ai.is_set_up() {
        laravel::abort!(404);
    }

    // The text is for the website that's being worked on, so it's written in that one's language.
    let workspace = Workspace::of(brief.request()).await?;
    let language = ai::language(&workspace.current()?.lang);

    let messages = json!([
        { "role": "system", "content": instructions(brief.kind, &language) },
        { "role": "user", "content": task(&brief) },
    ]);

    let text = ai::ask(ai, messages)
        .await
        .map_err(|problem| match problem {
            Problem::Unauthorized => "ai.write.unauthorized",
            Problem::Busy => "ai.write.busy",
            Problem::Rejected => "ai.write.rejected",
            Problem::Unreachable => "ai.write.unreachable",
            Problem::Empty => FAILED,
        })
        .and_then(|text| tidy(brief.kind, &text).ok_or(FAILED));

    match text {
        Ok(text) => Ok(Json(json!({ "text": text }))),
        Err(problem) => {
            let mut invalid = InvalidInput::new();
            invalid.add("about", problem);

            Err(invalid.into())
        }
    }
}

/// What the model is told about its job, whatever the text is about.
fn instructions(kind: Kind, language: &str) -> String {
    let format = match kind {
        Kind::Text => "Write a single line of plain text of at most 120 characters, without quotation marks around it.",
        Kind::Textarea => {
            "Write plain text without any markup. Keep it to one short paragraph unless more is asked for, \
             and separate paragraphs with a blank line."
        }
        Kind::Markdown => {
            "Write Markdown. Use paragraphs and, where they help, `##` and `###` headings, lists, and emphasis. \
             Don't wrap the text in a code block."
        }
        Kind::Richtext => {
            "Write HTML that uses only the tags <p>, <h2>, <h3>, <ul>, <ol>, <li>, <strong>, <em>, and <blockquote>. \
             Don't use attributes, don't write a whole document, and don't wrap the text in a code block."
        }
    };

    format!(
        "You write texts for the pages of a website. Write in {language}, whatever language you're asked in. \
         {format} \
         Stick to what you're told about the subject and don't make up facts such as names, numbers, or prices. \
         Answer with the text only, without a remark before or after it."
    )
}

/// What the editor asks for, with what's known about where the text goes.
fn task(brief: &Brief) -> String {
    let mut task = String::new();

    if let Some(title) = filled(&brief.title) {
        task.push_str(&format!("The page is called \"{title}\". "));
    }

    if let Some(field) = filled(&brief.field) {
        task.push_str(&format!("The text goes into the field \"{field}\". "));
    }

    format!("{task}This is what the text is about:\n\n{}", brief.about.trim())
}

fn filled(text: &Option<String>) -> Option<&str> {
    text.as_deref().map(str::trim).filter(|text| !text.is_empty())
}

/// A text as it's offered to the editor: in the field's format, without what models wrap it in.
fn tidy(kind: Kind, text: &str) -> Option<String> {
    let text = unfenced(text);

    let text = match kind {
        Kind::Text => {
            let line = text.split_whitespace().collect::<Vec<_>>().join(" ");

            line.trim_matches(|c: char| matches!(c, '"' | '„' | '“' | '”' | '«' | '»') || c.is_whitespace())
                .to_owned()
        }
        Kind::Textarea | Kind::Markdown => text.to_owned(),
        // Like what an editor types, the text is reduced to harmless formatting.
        Kind::Richtext => richtext::clean(text),
    };

    (!text.is_empty()).then_some(text)
}

/// The text without the code block some models put around it despite being told not to.
fn unfenced(text: &str) -> &str {
    let text = text.trim();

    text.strip_prefix("```")
        .and_then(|rest| rest.strip_suffix("```"))
        .and_then(|rest| rest.split_once('\n'))
        .map_or(text, |(_, body)| body.trim())
}

#[cfg(test)]
mod tests {
    use super::{Kind, tidy};

    #[test]
    fn a_text_arrives_in_the_fields_format() {
        assert_eq!(
            tidy(Kind::Text, " „Frische Brötchen,\njeden Morgen“ ").as_deref(),
            Some("Frische Brötchen, jeden Morgen")
        );
        assert_eq!(
            tidy(Kind::Markdown, "```markdown\n## Hallo\n\nWelt\n```").as_deref(),
            Some("## Hallo\n\nWelt")
        );
        assert_eq!(
            tidy(
                Kind::Richtext,
                "```html\n<p onclick=\"x()\">Hallo</p><script>x()</script>\n```"
            )
            .as_deref(),
            Some("<p>Hallo</p>")
        );
        assert_eq!(tidy(Kind::Richtext, "<p> </p>"), None);
        assert_eq!(tidy(Kind::Textarea, "  \n"), None);
    }
}
