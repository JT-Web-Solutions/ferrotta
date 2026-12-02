use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{admin, locale, site};

pub fn routes(route: &mut Router) {
    route.get("/", site::show);
    route.put("/locale", locale::update);

    route.prefix("/admin").group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.get("/login", admin::session::create);
            route.post("/login", admin::session::store);

            route.get("/forgot-password", admin::forgot_password::create);
            route
                .post("/forgot-password", admin::forgot_password::store)
                .middleware(Throttle::per_minute(5));

            route.get("/reset-password/{token}", admin::reset_password::edit);
            route
                .post("/reset-password", admin::reset_password::update)
                .middleware(Throttle::per_minute(5));
        });

        route.middleware(Authenticate).group(|route| {
            route.get("/", admin::dashboard::show);
            route.post("/logout", admin::session::destroy);

            route.get("/password", admin::password::edit);
            route.put("/password", admin::password::update);

            route.get("/docs/{page}", admin::docs::show);
            route.post("/uploads", admin::uploads::store);

            route.get("/assets", admin::assets::index);
            route.post("/assets", admin::assets::store);
            route.get("/assets/{asset}/edit", admin::assets::edit);
            route.put("/assets/{asset}", admin::assets::update);
            route.delete("/assets/{asset}", admin::assets::destroy);
            route.get("/asset-options", admin::asset_options::index);

            route.get("/collections", admin::collections::index);
            route.get("/collections/create", admin::collections::create);
            route.post("/collections", admin::collections::store);
            route.get("/collections/{collection}/edit", admin::collections::edit);
            route.put("/collections/{collection}", admin::collections::update);
            route.delete("/collections/{collection}", admin::collections::destroy);
            route.get("/collections/{collection}/entry-options", admin::entry_options::index);
            route.get("/navigation", admin::navigation::index);
            route.get("/navigation/create", admin::navigation::create);
            route.post("/navigation", admin::navigation::store);
            route.get("/navigation/{menu}/edit", admin::navigation::edit);
            route.put("/navigation/{menu}", admin::navigation::update);
            route.delete("/navigation/{menu}", admin::navigation::destroy);

            route.prefix("/collections/{collection}/entries").group(|route| {
                route.get("/", admin::entries::index);
                route.get("/create", admin::entries::create);
                route.post("/", admin::entries::store);
                route.get("/{entry}/edit", admin::entries::edit);
                route.put("/{entry}", admin::entries::update);
                route.delete("/{entry}", admin::entries::destroy);
            });
        });
    });

    // Whatever no route above answers may be an entry's page.
    route.fallback(site::show);
}
