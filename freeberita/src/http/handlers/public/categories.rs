use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::services::public_feed::{
    BATCH_LIMIT, PublicArticleCard, load_category_feed, load_nav_categories, load_search_feed,
};

#[laravel::query]
pub struct CategoryQuery {
    #[default]
    pub source: String,
}

#[laravel::query]
pub struct ArticlesApiQuery {
    #[default]
    pub category: String,
    #[default]
    pub source: String,
    #[default]
    pub q: String,
    #[default = 0]
    pub offset: u64,
}

#[derive(Serialize)]
struct ArticlesBatchResponse {
    articles: Vec<PublicArticleCard>,
    has_more: bool,
}

pub async fn show(Params(slug): Params<String>, Query(query): Query<CategoryQuery>) -> laravel::Result<View> {
    let nav_categories = load_nav_categories().await?;
    let active_source = query.source.trim().to_string();
    let source_opt = (!active_source.is_empty()).then_some(active_source.as_str());

    let Some(feed) = load_category_feed(&slug, source_opt, 0, BATCH_LIMIT).await? else {
        laravel::abort!(404);
    };

    Ok(view(
        "public.category",
        data! {
            nav_categories,
            active_nav => &feed.category.slug,
            category => feed.category,
            sources => feed.sources,
            active_source,
            articles => feed.articles,
            has_more => feed.has_more,
            next_offset => BATCH_LIMIT,
        },
    ))
}

pub async fn more(Query(query): Query<ArticlesApiQuery>) -> laravel::Result<Response> {
    if !query.category.trim().is_empty() {
        let source_opt = (!query.source.trim().is_empty()).then_some(query.source.trim());
        let Some(feed) = load_category_feed(query.category.trim(), source_opt, query.offset, BATCH_LIMIT).await? else {
            laravel::abort!(404);
        };

        return Ok(Json(ArticlesBatchResponse {
            articles: feed.articles,
            has_more: feed.has_more,
        })
        .into_response());
    }

    let search_data = load_search_feed(&query.q, query.offset, BATCH_LIMIT).await?;

    Ok(Json(ArticlesBatchResponse {
        articles: search_data.articles,
        has_more: search_data.has_more,
    })
    .into_response())
}
