use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{LimitUploads, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    admin, form_submissions, forms, image_variants, locale, robots, shared_files, shared_previews, site, sitemap,
};
use crate::http::middleware::{
    forget_pages_after_changes, limit_asset_uploads, permitted, permitted_to_change, permitted_to_edit_entries,
    permitted_to_view_entries, record_activity,
};
use crate::roles;

pub fn routes(route: &mut Router) {
    route.get("/", site::show);
    route.put("/locale", locale::update);
    route.get("/sitemap.xml", sitemap::show);
    route.get("/robots.txt", robots::show);
    route.get("/img/{asset}/{signature}/{name}", image_variants::show);
    route.get("/files/{asset}/{expires}/{signature}", shared_files::show);
    route.get("/preview/{entry}/{token}", shared_previews::show);

    route.get("/forms/{form}", forms::show);
    route
        .post("/forms/{form}", form_submissions::store)
        .middleware(Throttle::per_minute(30));

    route.prefix("/admin").group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.get("/login", admin::session::create);
            route.post("/login", admin::session::store);

            route.get("/setup", admin::first_user::create);
            route
                .post("/setup", admin::first_user::store)
                .middleware(Throttle::per_minute(5));

            route.get("/forgot-password", admin::forgot_password::create);
            route
                .post("/forgot-password", admin::forgot_password::store)
                .middleware(Throttle::per_minute(5));

            route.get("/two-factor-challenge", admin::two_factor_challenge::create);
            route
                .post("/two-factor-challenge", admin::two_factor_challenge::store)
                .middleware(Throttle::per_minute(10));

            route.get("/reset-password/{token}", admin::reset_password::edit);
            route
                .post("/reset-password", admin::reset_password::update)
                .middleware(Throttle::per_minute(5));
        });

        route
            .middleware((Authenticate, forget_pages_after_changes, record_activity))
            .group(|route| {
                route.get("/", admin::dashboard::show);
                route.post("/logout", admin::session::destroy);
                route.delete("/impersonation", admin::user_impersonations::destroy);

                route.put("/website", admin::chosen_website::update);

                route.get("/password", admin::password::edit);
                route.put("/password", admin::password::update);

                route.get("/two-factor", admin::two_factor::edit);
                route.post("/two-factor", admin::two_factor::store);
                route.put("/two-factor", admin::two_factor::update);
                route.delete("/two-factor", admin::two_factor::destroy);
                route.post("/two-factor/recovery-codes", admin::two_factor_recovery_codes::store);

                route.get("/search", admin::search::index);

                route.get("/docs", admin::docs::index);
                route.get("/docs/{page}", admin::docs::show);

                // Every editor uploads from an entry's fields, has texts written for them, and chooses among
                // what's there.
                route
                    .post("/assets", admin::assets::store)
                    .middleware(permitted_to_change)
                    .middleware(LimitUploads::none())
                    .middleware(limit_asset_uploads);
                route.get("/asset-options", admin::asset_options::index);
                route
                    .post("/generated-texts", admin::generated_texts::store)
                    .middleware(permitted_to_change)
                    .middleware(Throttle::per_minute(30));
                route.get("/assets/{asset}/file", admin::asset_files::show);
                route.get("/collections/{collection}/entry-options", admin::entry_options::index);
                route.get("/taxonomies/{taxonomy}/term-options", admin::term_options::index);
                route.get("/user-options", admin::user_options::index);

                // The list holds what the user's role lets them open.
                route.get("/collections", admin::collections::index);

                route
                    .get("/assets", admin::assets::index)
                    .middleware(permitted(&["assets.view", "assets.manage"]));
                route
                    .get("/assets/{asset}/edit", admin::assets::edit)
                    .middleware(permitted(&["assets.view"]));
                route.middleware(permitted(&["assets.edit"])).group(|route| {
                    route.put("/assets/{asset}", admin::assets::update);
                    route.delete("/assets/{asset}", admin::assets::destroy);
                    route
                        .post("/assets/{asset}/file", admin::asset_files::update)
                        .middleware(LimitUploads::none())
                        .middleware(limit_asset_uploads);
                    route.put("/selected-assets", admin::selected_assets::update);
                    route.delete("/selected-assets", admin::selected_assets::destroy);
                    route
                        .post("/assets/{asset}/alt-text", admin::asset_alt_texts::store)
                        .middleware(Throttle::per_minute(30));
                    route.post("/asset-folders", admin::asset_folders::store);
                    route.put("/asset-folders/{folder}", admin::asset_folders::update);
                    route.delete("/asset-folders/{folder}", admin::asset_folders::destroy);
                });
                route.middleware(permitted(&["assets.manage"])).group(|route| {
                    route.get("/asset-containers/create", admin::asset_containers::create);
                    route.post("/asset-containers", admin::asset_containers::store);
                    route.get("/asset-containers/{container}/edit", admin::asset_containers::edit);
                    route.put("/asset-containers/{container}", admin::asset_containers::update);
                    route.delete("/asset-containers/{container}", admin::asset_containers::destroy);
                });

                route.middleware(permitted(&["collections.manage"])).group(|route| {
                    route.get("/collections/create", admin::collections::create);
                    route.post("/collections", admin::collections::store);
                    route.get("/collections/{collection}/edit", admin::collections::edit);
                    route.put("/collections/{collection}", admin::collections::update);
                    route.delete("/collections/{collection}", admin::collections::destroy);

                    route.get("/workflows", admin::workflows::index);
                    route.get("/workflows/create", admin::workflows::create);
                    route.post("/workflows", admin::workflows::store);
                    route.get("/workflows/{workflow}/edit", admin::workflows::edit);
                    route.put("/workflows/{workflow}", admin::workflows::update);
                    route.delete("/workflows/{workflow}", admin::workflows::destroy);
                });

                route
                    .get("/forms", admin::forms::index)
                    .middleware(permitted(&["forms.view", "forms.manage"]));
                route
                    .delete(
                        "/forms/{form}/submissions/{submission}",
                        admin::form_submissions::destroy,
                    )
                    .middleware(permitted(&["forms.submissions"]));
                route.middleware(permitted(&["forms.view"])).group(|route| {
                    route.get("/forms/{form}/submissions", admin::form_submissions::index);
                    route.get("/forms/{form}/submissions/{submission}", admin::form_submissions::show);
                    route.get(
                        "/forms/{form}/submissions/{submission}/files/{field}",
                        admin::form_submission_files::show,
                    );
                    route.get("/forms/{form}/export", admin::form_exports::show);
                });
                route.middleware(permitted(&["forms.manage"])).group(|route| {
                    route.get("/forms/create", admin::forms::create);
                    route.post("/forms", admin::forms::store);
                    route.get("/forms/{form}/edit", admin::forms::edit);
                    route.put("/forms/{form}", admin::forms::update);
                    route.delete("/forms/{form}", admin::forms::destroy);
                });

                route.middleware(permitted(&["redirects.view"])).group(|route| {
                    route.get("/redirects", admin::redirects::index);
                    route.get("/redirects/missing", admin::missing_pages::index);
                    route.get("/redirects/{redirect}/edit", admin::redirects::edit);
                });
                route.middleware(permitted(&["redirects.edit"])).group(|route| {
                    route.get("/redirects/create", admin::redirects::create);
                    route.delete("/redirects/missing", admin::missing_page_log::destroy);
                    route.delete("/redirects/missing/{page}", admin::missing_pages::destroy);
                    route.post("/redirects", admin::redirects::store);
                    route.put("/redirects/{redirect}", admin::redirects::update);
                    route.delete("/redirects/{redirect}", admin::redirects::destroy);
                });

                route
                    .get("/globals", admin::globals::index)
                    .middleware(permitted(&["globals.view", "globals.manage"]));
                route
                    .get("/globals/{set}/edit", admin::globals::edit)
                    .middleware(permitted(&["globals.view"]));
                route
                    .put("/globals/{set}", admin::globals::update)
                    .middleware(permitted(&["globals.edit"]));
                route.middleware(permitted(&["globals.manage"])).group(|route| {
                    route.get("/globals/create", admin::globals::create);
                    route.post("/globals", admin::globals::store);
                    route.delete("/globals/{set}", admin::globals::destroy);
                    route.get("/globals/{set}/blueprint", admin::global_blueprints::edit);
                    route.put("/globals/{set}/blueprint", admin::global_blueprints::update);
                });

                route
                    .get("/taxonomies", admin::taxonomies::index)
                    .middleware(permitted(&["taxonomies.view", "taxonomies.manage"]));
                route.middleware(permitted(&["taxonomies.view"])).group(|route| {
                    route.get("/taxonomies/{taxonomy}/terms", admin::terms::index);
                    route.get("/taxonomies/{taxonomy}/terms/{term}/edit", admin::terms::edit);
                });
                route.middleware(permitted(&["taxonomies.manage"])).group(|route| {
                    route.get("/taxonomies/create", admin::taxonomies::create);
                    route.post("/taxonomies", admin::taxonomies::store);
                    route.get("/taxonomies/{taxonomy}/edit", admin::taxonomies::edit);
                    route.put("/taxonomies/{taxonomy}", admin::taxonomies::update);
                    route.delete("/taxonomies/{taxonomy}", admin::taxonomies::destroy);
                });
                route.middleware(permitted(&["taxonomies.edit"])).group(|route| {
                    route.post("/taxonomies/{taxonomy}/terms", admin::terms::store);
                    route.put("/taxonomies/{taxonomy}/terms/{term}", admin::terms::update);
                    route.delete("/taxonomies/{taxonomy}/terms/{term}", admin::terms::destroy);
                    route.post("/taxonomies/{taxonomy}/term-options", admin::term_options::store);
                });

                route
                    .get("/navigation", admin::navigation::index)
                    .middleware(permitted(&["navigation.view", "navigation.manage"]));
                route
                    .get("/navigation/{menu}/edit", admin::navigation::edit)
                    .middleware(permitted(&["navigation.view"]));
                route.middleware(permitted(&["navigation.edit"])).group(|route| {
                    route.put("/navigation/{menu}", admin::navigation::update);
                    route.delete("/navigation/{menu}/own", admin::website_menus::destroy);
                });
                route.middleware(permitted(&["navigation.manage"])).group(|route| {
                    route.get("/navigation/create", admin::navigation::create);
                    route.post("/navigation", admin::navigation::store);
                    route.delete("/navigation/{menu}", admin::navigation::destroy);
                });

                route.middleware(permitted(&["settings"])).group(|route| {
                    route.get("/settings", admin::settings::index);
                    route.get("/settings/cache", admin::page_cache_settings::edit);
                    route.put("/settings/cache", admin::page_cache_settings::update);
                    route.post("/settings/cache/pages", admin::cached_pages::store);
                    route.delete("/settings/cache/pages", admin::cached_pages::destroy);
                    route.get("/settings/logo", admin::logo::edit);
                    route.post("/settings/logo", admin::logo::update);
                    route.delete("/settings/logo", admin::logo::destroy);
                    route.get("/settings/websites", admin::websites::index);
                    route.get("/settings/websites/create", admin::websites::create);
                    route.post("/settings/websites", admin::websites::store);
                    route.get("/settings/websites/{website}/edit", admin::websites::edit);
                    route.put("/settings/websites/{website}", admin::websites::update);
                    route.delete("/settings/websites/{website}", admin::websites::destroy);
                    route.get("/settings/tracking", admin::tracking_settings::edit);
                    route.put("/settings/tracking", admin::tracking_settings::update);
                    route.get("/settings/email", admin::mail_settings::show);
                    route
                        .post("/settings/email/tests", admin::test_emails::store)
                        .middleware(Throttle::per_minute(5));
                    route.get("/settings/search", admin::search_settings::show);
                    route.post("/settings/search/index", admin::search_index::store);
                    route.get("/settings/api", admin::api_settings::edit);
                    route.put("/settings/api", admin::api_settings::update);
                    // A new token's page stays at this address, so reloading it must lead somewhere.
                    route.get("/settings/api/tokens", admin::api_tokens::index);
                    route.post("/settings/api/tokens", admin::api_tokens::store);
                    route.delete("/settings/api/tokens/{token}", admin::api_tokens::destroy);
                    route.get("/settings/api/webhooks", admin::api_webhooks::index);
                    route.post("/settings/api/webhooks", admin::api_webhooks::store);
                    route.delete("/settings/api/webhooks/{webhook}", admin::api_webhooks::destroy);
                    route.get("/settings/backups", admin::backups::index);
                    route.post("/settings/backups", admin::backups::store);
                    route.get("/settings/backups/{backup}", admin::backups::show);
                    route.delete("/settings/backups/{backup}", admin::backups::destroy);
                    route.post(
                        "/settings/backups/{backup}/restoration",
                        admin::backup_restorations::store,
                    );
                    route.get("/settings/system", admin::system::show);
                    route.get("/settings/license", admin::license::show);
                });

                route.middleware(permitted(&["users"])).group(|route| {
                    route.get("/users", admin::users::index);
                    route.get("/users/create", admin::users::create);
                    route.post("/users", admin::users::store);
                    route.get("/users/{user}/edit", admin::users::edit);
                    route.put("/users/{user}", admin::users::update);
                    route.delete("/users/{user}", admin::users::destroy);

                    route
                        .post("/users/{user}/impersonation", admin::user_impersonations::store)
                        .middleware(permitted(&[roles::IMPERSONATE]));

                    route.delete("/users/{user}/two-factor", admin::user_two_factor::destroy);

                    route.get("/activity", admin::activity::index);

                    route.get("/roles", admin::roles::index);
                    route.get("/roles/create", admin::roles::create);
                    route.post("/roles", admin::roles::store);
                    route.get("/roles/{role}/edit", admin::roles::edit);
                    route.put("/roles/{role}", admin::roles::update);
                    route.delete("/roles/{role}", admin::roles::destroy);
                });

                route.middleware(permitted_to_edit_entries).group(|route| {
                    route.get("/collections/{collection}/import", admin::entry_imports::create);
                    route.post("/collections/{collection}/import", admin::entry_imports::store);
                });

                route
                    .prefix("/collections/{collection}/selected-entries")
                    .middleware(permitted_to_edit_entries)
                    .group(|route| {
                        route.put("/", admin::selected_entries::update);
                        route.delete("/", admin::selected_entries::destroy);
                    });

                route
                    .get("/collections/{collection}/tree", admin::entry_tree::edit)
                    .middleware(permitted_to_view_entries);
                route
                    .put("/collections/{collection}/tree", admin::entry_tree::update)
                    .middleware(permitted_to_edit_entries);

                route
                    .prefix("/collections/{collection}/entries")
                    .middleware(permitted_to_view_entries)
                    .group(|route| {
                        route.get("/", admin::entries::index);
                        route.get("/{entry}/edit", admin::entries::edit);
                        route.get("/{entry}/preview", admin::entry_previews::show);
                        route.get("/{entry}/revisions/{revision}", admin::entry_revisions::show);
                    });

                route
                    .prefix("/collections/{collection}/entries")
                    .middleware(permitted_to_edit_entries)
                    .group(|route| {
                        route.get("/create", admin::entries::create);
                        route.post("/", admin::entries::store);
                        route.put("/{entry}", admin::entries::update);
                        route.delete("/{entry}", admin::entries::destroy);
                        route.post("/{entry}/preview", admin::entry_previews::store);
                        route.post("/{entry}/localizations", admin::entry_localizations::store);
                        route.delete("/{entry}/publication", admin::entry_publications::destroy);
                        route.delete("/{entry}/draft", admin::entry_drafts::destroy);
                        route.delete("/{entry}/review", admin::entry_reviews::destroy);
                        route.post("/{entry}/approval", admin::entry_approvals::store);
                        route.post("/{entry}/rejection", admin::entry_rejections::store);
                        route.post(
                            "/{entry}/revisions/{revision}/restoration",
                            admin::entry_restorations::store,
                        );
                    });
            });
    });

    // Whatever no route above answers may be an entry's page.
    route.fallback(site::show);
}
