use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::public;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/public/feed", public::home::sidebar_feed);
    route.get("/public/articles", public::categories::more);

    route.fallback(async || laravel::abort(404));
}
