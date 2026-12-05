use laravel::prelude::*;
use laravel::view::View;

use crate::services::public_feed::{BATCH_LIMIT, load_nav_categories, load_search_feed};

#[laravel::query]
pub struct SearchQuery {
    #[default]
    pub q: String,
}

pub async fn index(Query(query): Query<SearchQuery>) -> laravel::Result<View> {
    let nav_categories = load_nav_categories().await?;
    let search_q = query.q.trim().to_string();
    let results = load_search_feed(&search_q, 0, BATCH_LIMIT).await?;

    Ok(view(
        "public.search",
        data! {
            nav_categories,
            active_nav => "",
            q => search_q,
            articles => results.articles,
            has_more => results.has_more,
            total => results.total,
            next_offset => BATCH_LIMIT,
        },
    ))
}
