use laravel::prelude::*;
use laravel::view::View;

use crate::services::public_feed::load_nav_categories;

pub async fn index() -> laravel::Result<View> {
    let nav_categories = load_nav_categories().await?;

    Ok(view(
        "public.bookmark",
        data! {
            nav_categories,
            active_nav => "bookmark",
        },
    ))
}
