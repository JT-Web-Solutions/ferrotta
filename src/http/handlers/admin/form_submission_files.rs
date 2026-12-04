use laravel::prelude::*;
use laravel::storage::FileResponse;

use super::form_submissions::found;
use crate::form_uploads;
use crate::forms::Form;

/// Hands out a file a visitor sent along with a submission.
pub async fn show(
    Params((form, submission, field)): Params<(String, i64, String)>,
    request: Request,
) -> laravel::Result<FileResponse> {
    let form = Form::find(&form).await?.or_abort(404)?;
    let submission = found(&form, submission, &request).await?;

    form_uploads::download(&submission.data[field.as_str()])?.or_abort(404)
}
