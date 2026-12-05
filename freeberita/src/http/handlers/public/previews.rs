use laravel::cookie::Cookie;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Article, ArticleClick};
use crate::services::markdown::render_safe_article_html;
use crate::services::public_feed::{
    load_nav_categories, load_related_articles, present_article, record_click_cooldown,
};

const CLICK_COOLDOWN_COOKIE: &str = "fb_recent_clicks";

pub async fn show(mut article: Article, request: Request) -> laravel::Result<Response> {
    if article.is_hidden {
        laravel::abort!(404);
    }

    let mut updated_cookie: Option<String> = None;

    if !request.prefetch() {
        let now_ts = laravel::now().timestamp();
        let (is_fresh_click, next_cookie_val) = record_click_cooldown(
            request.cookie(CLICK_COOLDOWN_COOKIE).as_deref(),
            article.id,
            now_ts.as_second(),
        );

        if is_fresh_click {
            update!(article { click_count += 1 }).await?;
            create!(ArticleClick {
                article_id: article.id,
                clicked_at: now_ts,
            })
            .await?;
            updated_cookie = Some(next_cookie_val);
        }
    }

    article.load(Article::category).await?;

    let nav_categories = load_nav_categories().await?;
    let related = load_related_articles(article.category_id, article.id).await?;
    let content_html = if article.is_manual {
        article
            .content
            .as_deref()
            .map(render_safe_article_html)
            .unwrap_or_default()
    } else {
        String::new()
    };

    let card = present_article(article);
    let active_nav = card.category_slug.clone();

    let mut response = view(
        "public.preview",
        data! {
            nav_categories,
            active_nav,
            article => card,
            content_html,
            related,
        },
    )
    .into_response();

    if let Some(cookie_val) = updated_cookie {
        response = response.with_cookie(Cookie::new(CLICK_COOLDOWN_COOKIE, cookie_val).max_age(10.minutes()));
    }

    Ok(response)
}
