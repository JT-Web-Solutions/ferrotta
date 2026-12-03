use laravel::http::Download;
use laravel::prelude::*;

use crate::forms::Form;
use crate::locale;
use crate::models::FormSubmission;
use crate::websites::Workspace;

/// Hands out everything visitors of the chosen website sent through a form as a CSV file.
pub async fn show(Params(form): Params<String>, request: Request) -> laravel::Result<Download> {
    let form = Form::find(&form).await?.or_abort(404)?;
    let locale = locale::resolve(&request);
    let workspace = Workspace::of(&request).await?;
    let website = workspace.current()?;
    let questions: Vec<_> = form.questions().collect();

    let submissions = FormSubmission::query()
        .filter(FormSubmission::form.eq(&form.handle))
        .filter(FormSubmission::site.eq(&website.handle))
        .order_by(FormSubmission::id.asc())
        .get()
        .await?;

    // The mark at the start tells spreadsheets that the file is UTF-8.
    let mut csv = String::from('\u{feff}');
    let mut heading = vec![locale::translate(locale, "forms.submitted_at")];

    heading.extend(questions.iter().map(|field| field.label_in(locale)));
    push_row(&mut csv, &heading);

    for submission in submissions {
        let mut row = vec![submission.created_at.to_string()];

        row.extend(
            questions
                .iter()
                .map(|field| Form::readable(field, submission.data.get(&field.handle), locale)),
        );
        push_row(&mut csv, &row);
    }

    Ok(Download::new(format!("{}.csv", form.handle), csv))
}

fn push_row(csv: &mut String, cells: &[String]) {
    let cells: Vec<String> = cells.iter().map(|cell| quoted(cell)).collect();

    csv.push_str(&cells.join(","));
    csv.push_str("\r\n");
}

fn quoted(cell: &str) -> String {
    // A spreadsheet would run what a visitor typed as a formula, so such a cell is marked as text.
    let formula = cell.starts_with(['=', '+', '-', '@', '\t', '\r']);

    format!("\"{}{}\"", if formula { "'" } else { "" }, cell.replace('"', "\"\""))
}
