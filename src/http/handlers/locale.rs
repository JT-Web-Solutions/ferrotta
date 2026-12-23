use laravel::prelude::*;

use crate::locale;

#[laravel::input]
#[validate(anyone)]
pub struct UpdateLocale {
    #[validate(required, one_of(["en", "de"]))]
    locale: String,
}

pub async fn update(session: Session, form: Valid<UpdateLocale>) -> Redirect {
    session.put(locale::SESSION_KEY, &form.locale);

    Redirect::back()
}
