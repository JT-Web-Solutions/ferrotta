use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::handlers::admin::user_impersonations::SESSION_KEY;
use crate::http::handlers::admin::{forgot_password, reset_password};
use crate::locale;
use crate::mail::Invitation;
use crate::models::User;
use crate::roles::Role;

const MAX_LENGTH: usize = 255;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveUser {
    name: Option<String>,
    #[transform(lowercase)]
    #[validate(email.message("validation.email"))]
    email: Option<String>,
    /// The handle of the user's role.
    role: Option<String>,
}

/// A user's values once they passed the rules.
struct Checked {
    name: String,
    email: String,
    role: String,
}

#[derive(Serialize)]
struct Listed {
    id: i64,
    name: String,
    email: String,
    role: String,
    /// Whether signing in asks the user for a code.
    two_factor: bool,
}

impl From<User> for Listed {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            two_factor: user.has_two_factor(),
            name: user.name,
            email: user.email,
            role: user.role,
        }
    }
}

pub async fn index(Authenticated(me): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let users = User::query()
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .get()
        .await?;

    let mut impersonable = Vec::new();

    for user in &users {
        if impersonates(&me, user, &request).await? {
            impersonable.push(user.id);
        }
    }

    let users: Vec<Listed> = users.into_iter().map(Listed::from).collect();

    Ok(inertia::render(
        "Admin/Users/Index",
        props! { users => users, roles => roles(&request).await?, impersonable => impersonable },
    ))
}

pub async fn create(request: Request) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/Users/Create",
        props! { roles => roles(&request).await? },
    ))
}

/// Creates the user and emails them a link to choose their password, so no password is passed on.
pub async fn store(passwords: Passwords<User>, form: ValidRequest<SaveUser>) -> laravel::Result<Redirect> {
    let checked = check(&form, None).await?;
    let locale = locale::resolve(form.request());

    create!(User {
        name: &checked.name,
        email: &checked.email,
        email_verified_at: laravel::now(),
        role: &checked.role,
        // Nobody knows this password; the invitation's link replaces it.
        password: &laravel::str::random(64),
    })
    .await?;

    passwords
        .send_reset_link_with(&checked.email, async |user, token| {
            let url = route!(reset_password::edit, token = &token, email = &checked.email)?;
            let forgot_url = route!(forgot_password::create)?;

            mail::to(&user).queue(Invitation::new(locale, url, forgot_url)).await
        })
        .await?;

    Ok(redirect!(index).with("status", "users.invited"))
}

pub async fn edit(
    Authenticated(me): Authenticated<User>,
    Params(user): Params<i64>,
    request: Request,
) -> laravel::Result<Page> {
    let user = User::find(user).await?.or_abort(404)?;
    let impersonable = impersonates(&me, &user, &request).await?;

    Ok(inertia::render(
        "Admin/Users/Edit",
        props! { user => Listed::from(user), roles => roles(&request).await?, impersonable => impersonable },
    ))
}

pub async fn update(
    Authenticated(me): Authenticated<User>,
    Params(user): Params<i64>,
    form: Valid<SaveUser>,
) -> laravel::Result<Redirect> {
    let mut user = User::find(user).await?.or_abort(404)?;
    let checked = check(&form, Some(&user)).await?;

    // Nobody changes their own role, so nobody shuts themselves out by accident.
    if user.id == me.id && checked.role != user.role {
        let mut invalid = InvalidInput::new();
        invalid.add("role", "users.own_role");

        return Err(invalid.into());
    }

    update!(user {
        name: &checked.name,
        email: &checked.email,
        role: &checked.role,
    })
    .await?;

    Ok(redirect!(index).with("status", "users.updated"))
}

pub async fn destroy(Authenticated(me): Authenticated<User>, Params(user): Params<i64>) -> laravel::Result<Redirect> {
    let user = User::find(user).await?.or_abort(404)?;

    if user.id == me.id {
        laravel::abort!(403);
    }

    user.delete().await?;

    Ok(redirect!(index).with("status", "users.deleted"))
}

async fn check(form: &SaveUser, editing: Option<&User>) -> laravel::Result<Checked> {
    let mut errors = InvalidInput::new();
    let name = form.name.as_deref().unwrap_or_default().trim();
    let email = form.email.as_deref().unwrap_or_default().trim();

    if name.is_empty() {
        errors.add("name", "validation.required");
    } else if name.chars().count() > MAX_LENGTH {
        errors.add("name", "validation.too_long");
    }

    if email.is_empty() {
        errors.add("email", "validation.required");
    } else if email.chars().count() > MAX_LENGTH {
        errors.add("email", "validation.too_long");
    } else {
        let taken = User::query()
            .filter(User::email.eq(email))
            .first()
            .await?
            .is_some_and(|other| Some(other.id) != editing.map(|user| user.id));

        if taken {
            errors.add("email", "validation.email_taken");
        }
    }

    let role = form.role.as_deref().unwrap_or_default().trim();

    if role.is_empty() {
        errors.add("role", "validation.required");
    } else if Role::find(role).await?.is_none() {
        errors.add("role", "validation.option");
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(Checked {
        name: name.to_owned(),
        email: email.to_owned(),
        role: role.to_owned(),
    })
}

/// Whether the signed-in user may sign in as another one: see `user_impersonations::store`.
async fn impersonates(me: &User, user: &User, request: &Request) -> laravel::Result<bool> {
    let switched = request.session().is_ok_and(|session| session.has(SESSION_KEY));

    Ok(user.id != me.id && !switched && Role::of(me).await?.covers(&Role::of(user).await?))
}

/// The roles a user can be given, with their names in the admin's language.
async fn roles(request: &Request) -> laravel::Result<Vec<Value>> {
    let locale = locale::resolve(request);

    Ok(Role::all()
        .await?
        .into_iter()
        .map(|role| json!({ "handle": role.handle, "title": role.title.in_locale(locale) }))
        .collect())
}
