use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{admin, locale, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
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
        });
    });

    route.fallback(async || laravel::abort(404));
}
