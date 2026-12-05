use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Article, RssSource};

#[derive(Serialize)]
struct TopArticleRow {
    id: i64,
    title: String,
    source_name: String,
    category_name: String,
    click_count: i64,
    is_manual: bool,
    is_pinned: bool,
    published_at: String,
}

#[derive(Serialize)]
struct ErrorSourceRow {
    id: i64,
    name: String,
    rss_url: String,
    last_synced_at: String,
    last_error: String,
}

#[laravel::auth::page(home)]
pub async fn index() -> laravel::Result<View> {
    let active_articles_count = Article::query().filter(Article::is_hidden.eq(false)).count().await?;

    let active_sources_count = RssSource::query().filter(RssSource::is_active.eq(true)).count().await?;

    let error_sources_count = RssSource::query()
        .filter(RssSource::last_status.eq("ERROR"))
        .count()
        .await?;

    let total_clicks: i64 = Article::query().sum(Article::click_count).await?.unwrap_or(0);

    let latest_sync_ts = RssSource::query()
        .filter(RssSource::last_synced_at.is_not_null())
        .order_by(RssSource::last_synced_at.desc())
        .value(RssSource::last_synced_at)
        .await?
        .flatten();

    let last_synced_label = latest_sync_ts
        .map(|ts| {
            ts.in_tz("Asia/Jakarta")
                .map(|z| z.format("%d %b %Y %H:%M WIB"))
                .unwrap_or_else(|_| ts.format("%d %b %Y %H:%M UTC"))
        })
        .unwrap_or_else(|| "Belum Pernah".to_string());

    let top_articles: Vec<TopArticleRow> = Article::query()
        .with(Article::category)
        .filter(Article::is_hidden.eq(false))
        .order_by(Article::click_count.desc())
        .order_by(Article::id.desc())
        .limit(10)
        .get()
        .await?
        .into_iter()
        .map(|article| {
            let published_at = article
                .published_at
                .in_tz("Asia/Jakarta")
                .map(|z| z.format("%d %b %H:%M"))
                .unwrap_or_else(|_| article.published_at.format("%d %b %H:%M"));

            TopArticleRow {
                id: article.id,
                title: article.title,
                source_name: article.source_name,
                category_name: article.category.name.clone(),
                click_count: article.click_count,
                is_manual: article.is_manual,
                is_pinned: article.is_pinned,
                published_at,
            }
        })
        .collect();

    let error_sources: Vec<ErrorSourceRow> = RssSource::query()
        .filter(RssSource::last_status.eq("ERROR"))
        .order_by(RssSource::last_synced_at.desc())
        .order_by(RssSource::id.desc())
        .limit(10)
        .get()
        .await?
        .into_iter()
        .map(|source| {
            let synced = source
                .last_synced_at
                .map(|ts| {
                    ts.in_tz("Asia/Jakarta")
                        .map(|z| z.format("%d %b %H:%M WIB"))
                        .unwrap_or_else(|_| ts.format("%d %b %H:%M UTC"))
                })
                .unwrap_or_else(|| "-".to_string());

            ErrorSourceRow {
                id: source.id,
                name: source.name,
                rss_url: source.rss_url,
                last_synced_at: synced,
                last_error: source
                    .last_error
                    .unwrap_or_else(|| "Gagal terhubung ke sumber RSS".to_string()),
            }
        })
        .collect();

    Ok(view(
        "admin.dashboard",
        data! {
            active_articles_count,
            active_sources_count,
            error_sources_count,
            total_clicks,
            last_synced_label,
            top_articles,
            error_sources,
        },
    ))
}
