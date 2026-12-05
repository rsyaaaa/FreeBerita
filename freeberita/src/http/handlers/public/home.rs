use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::services::public_feed::{load_homepage_data, load_nav_categories, load_sidebar_articles};

#[laravel::query]
pub struct HomeQuery {
    #[default]
    pub tab: String,
}

#[laravel::query]
pub struct SidebarApiQuery {
    #[default]
    pub tab: String,
    pub exclude_id: Option<i64>,
}

#[derive(Serialize)]
struct SidebarApiResponse {
    tab: String,
    articles: Vec<crate::services::public_feed::PublicArticleCard>,
}

pub async fn index(Query(query): Query<HomeQuery>) -> laravel::Result<View> {
    let active_tab = if query.tab.eq_ignore_ascii_case("terpopuler") {
        "terpopuler"
    } else {
        "terkini"
    };

    let nav_categories = load_nav_categories().await?;
    let home = load_homepage_data(active_tab).await?;

    Ok(view(
        "public.home",
        data! {
            nav_categories,
            active_tab,
            active_nav => active_tab,
            hero => home.hero,
            sidebar => home.sidebar,
            category_blocks => home.category_blocks,
        },
    ))
}

pub async fn sidebar_feed(Query(query): Query<SidebarApiQuery>) -> laravel::Result<Response> {
    let active_tab = if query.tab.eq_ignore_ascii_case("terpopuler") {
        "terpopuler"
    } else {
        "terkini"
    };

    let articles = load_sidebar_articles(active_tab, query.exclude_id).await?;

    Ok(Json(SidebarApiResponse {
        tab: active_tab.to_string(),
        articles,
    })
    .into_response())
}
