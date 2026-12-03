use laravel::prelude::*;

use crate::navigation::Navigation;
use crate::websites::Workspace;

/// Drops the menu a website has of its own, so it shows the default website's again.
pub async fn destroy(Params(menu): Params<String>, request: Request) -> laravel::Result<Redirect> {
    let mut menu = Navigation::find(&menu).await?.or_abort(404)?;
    let workspace = Workspace::of(&request).await?;

    menu.websites.remove(&workspace.current()?.handle);
    menu.save().await?;

    Ok(Redirect::back().with("status", "navigation.own.removed"))
}
