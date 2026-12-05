use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{admin, public};
use crate::http::middleware::share_admin;

pub fn routes(route: &mut Router) {
    route.get("/", public::home::index);
    route.get("/kategori/{slug}", public::categories::show);
    route.get("/preview/{article}", public::previews::show);
    route.get("/search", public::search::index);
    route.get("/bookmark", public::bookmarks::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/admin/login", admin::auth::create);
        route.post("/admin/login", admin::auth::store);
    });

    route.middleware((Authenticate, share_admin)).group(|route| {
        route.post("/admin/logout", admin::auth::destroy);
        route.get("/admin", admin::dashboard::index);

        route.get("/admin/profile", admin::profile::show);
        route.put("/admin/profile", admin::profile::update);
        route.put("/admin/profile/password", admin::profile::update_password);

        route.get("/admin/users", admin::users::index);
        route.post("/admin/users", admin::users::store);
        route.delete("/admin/users/{admin}", admin::users::destroy);

        route.get("/admin/categories", admin::categories::index);
        route.post("/admin/categories", admin::categories::store);
        route.put("/admin/categories/{category}", admin::categories::update);
        route.delete("/admin/categories/{category}", admin::categories::destroy);

        route.get("/admin/sources", admin::sources::index);
        route.post("/admin/sources", admin::sources::store);
        route.put("/admin/sources/{rss_source}", admin::sources::update);
        route.post("/admin/sources/{rss_source}/toggle", admin::sources::toggle);
        route.delete("/admin/sources/{rss_source}", admin::sources::destroy);
        route.post("/admin/sources/sync", admin::source_syncs::store);

        route.get("/admin/articles", admin::articles::index);
        route.get("/admin/articles/create", admin::articles::create_form);
        route.post("/admin/articles", admin::articles::store);
        route.get("/admin/articles/{article}/edit", admin::articles::edit);
        route.put("/admin/articles/{article}", admin::articles::update);
        route.delete("/admin/articles/{article}", admin::articles::destroy);
        route.post("/admin/articles/{article}/pin", admin::article_pins::store);
        route.delete("/admin/articles/{article}/pin", admin::article_pins::destroy);
        route.post("/admin/articles/{article}/hide", admin::article_hides::store);
        route.delete("/admin/articles/{article}/hide", admin::article_hides::destroy);

        route.get("/admin/blacklist", admin::blacklist::index);
        route.post("/admin/blacklist", admin::blacklist::store);
        route.delete("/admin/blacklist/{blacklisted_keyword}", admin::blacklist::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
