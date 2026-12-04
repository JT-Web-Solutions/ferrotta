use laravel::prelude::*;
use serde::Serialize;

use super::terms::{self, SaveTerm};
use crate::models::Term;

const LIMIT: u64 = 20;

#[laravel::query]
pub struct Wanted {
    /// Text to look for in titles.
    search: Option<String>,
    /// Comma-separated ids to look up instead, such as the terms a field already holds.
    ids: Option<String>,
}

#[derive(Serialize)]
pub struct TermOption {
    id: i64,
    title: String,
}

impl From<Term> for TermOption {
    fn from(term: Term) -> Self {
        Self {
            id: term.id,
            title: term.title,
        }
    }
}

/// The terms of a taxonomy that a `terms` field can hold.
pub async fn index(
    Params(taxonomy): Params<String>,
    Query(wanted): Query<Wanted>,
) -> laravel::Result<Json<Vec<TermOption>>> {
    let taxonomy = terms::find_taxonomy(&taxonomy).await?;
    let mut found = Term::query().filter(Term::taxonomy.eq(&taxonomy.handle));

    if let Some(ids) = &wanted.ids {
        let ids: Vec<i64> = ids.split(',').filter_map(|id| id.trim().parse().ok()).collect();

        found = found.filter(Term::id.is_in(ids));
    } else {
        if let Some(search) = wanted
            .search
            .as_deref()
            .map(str::trim)
            .filter(|search| !search.is_empty())
        {
            found = found.filter(Term::title.contains(search));
        }

        found = found.limit(LIMIT);
    }

    let options = found.order_by(Term::title).get().await?;

    Ok(Json(options.into_iter().map(TermOption::from).collect()))
}

/// Adds a term from an entry's field, where an editor typed a word the taxonomy didn't have yet.
pub async fn store(Params(taxonomy): Params<String>, form: Valid<SaveTerm>) -> laravel::Result<Json<TermOption>> {
    let taxonomy = terms::find_taxonomy(&taxonomy).await?;

    Ok(Json(terms::create(&taxonomy, &form).await?.into()))
}
