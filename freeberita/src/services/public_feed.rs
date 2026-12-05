use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Article, Category};

pub const SIDEBAR_LIMIT: u64 = 6;
pub const CATEGORY_GRID_LIMIT: u64 = 4;
pub const BATCH_LIMIT: u64 = 12;

#[derive(Debug, Clone, Serialize)]
pub struct CategoryNav {
    pub id: i64,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicArticleCard {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub thumbnail: Option<String>,
    pub source_name: String,
    pub author_name: Option<String>,
    pub category_name: String,
    pub category_slug: String,
    pub relative_time: String,
    pub published_label: String,
    pub published_iso: String,
    pub link: Option<String>,
    pub is_manual: bool,
    pub is_pinned: bool,
    pub click_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CategoryBlock {
    pub category: CategoryNav,
    pub articles: Vec<PublicArticleCard>,
}

#[derive(Debug, Clone)]
pub struct HomepageData {
    pub hero: Option<PublicArticleCard>,
    pub sidebar: Vec<PublicArticleCard>,
    pub category_blocks: Vec<CategoryBlock>,
}

#[derive(Debug, Clone)]
pub struct CategoryFeedData {
    pub category: CategoryNav,
    pub sources: Vec<String>,
    pub articles: Vec<PublicArticleCard>,
    pub has_more: bool,
}

#[derive(Debug, Clone)]
pub struct SearchFeedData {
    pub articles: Vec<PublicArticleCard>,
    pub has_more: bool,
    pub total: u64,
}

#[derive(Debug, db::FromRow)]
struct PopularIdRow {
    id: i64,
}

#[derive(Debug, db::FromRow)]
struct SourceNameRow {
    source_name: String,
}

pub async fn load_nav_categories() -> laravel::Result<Vec<CategoryNav>> {
    let categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;

    Ok(categories
        .into_iter()
        .map(|cat| CategoryNav {
            id: cat.id,
            name: cat.name,
            slug: cat.slug,
        })
        .collect())
}

pub async fn load_homepage_data(tab: &str) -> laravel::Result<HomepageData> {
    let nav_categories = load_nav_categories().await?;
    let hero = resolve_hero_article().await?;
    let exclude_id = hero.as_ref().map(|article| article.id);

    let sidebar = load_sidebar_articles(tab, exclude_id).await?;

    let mut category_blocks = Vec::new();
    for cat in nav_categories {
        let mut query = Article::query()
            .with(Article::category)
            .filter(Article::is_hidden.eq(false) & Article::category_id.eq(cat.id));

        if let Some(hero_id) = exclude_id {
            query = query.filter(Article::id.ne(hero_id));
        }

        let articles: Vec<PublicArticleCard> = query
            .order_by(Article::published_at.desc())
            .order_by(Article::id.desc())
            .limit(CATEGORY_GRID_LIMIT)
            .get()
            .await?
            .into_iter()
            .map(present_article)
            .collect();

        if !articles.is_empty() {
            category_blocks.push(CategoryBlock {
                category: cat,
                articles,
            });
        }
    }

    Ok(HomepageData {
        hero,
        sidebar,
        category_blocks,
    })
}

pub async fn load_sidebar_articles(tab: &str, exclude_id: Option<i64>) -> laravel::Result<Vec<PublicArticleCard>> {
    if tab.eq_ignore_ascii_case("terpopuler") {
        let cutoff_48h = laravel::now().minus(48.hours()).timestamp();
        let excluded = exclude_id.unwrap_or(-1);

        let ranked_ids: Vec<i64> = db::query!(
            "SELECT a.id
             FROM articles a
             LEFT JOIN (
                 SELECT article_id, COUNT(*) AS recent_clicks
                 FROM article_clicks
                 WHERE clicked_at >= {cutoff_48h}
                 GROUP BY article_id
             ) c ON c.article_id = a.id
             WHERE a.is_hidden = 0 AND a.id != {excluded}
             ORDER BY COALESCE(c.recent_clicks, 0) DESC, a.click_count DESC, a.published_at DESC, a.id DESC
             LIMIT {SIDEBAR_LIMIT}"
        )
        .select_as::<PopularIdRow>()
        .await?
        .into_iter()
        .map(|row| row.id)
        .collect();

        if ranked_ids.is_empty() {
            return Ok(Vec::new());
        }

        let loaded = Article::query()
            .with(Article::category)
            .filter(Article::id.is_in(ranked_ids.clone()))
            .get()
            .await?;

        let mut by_id: HashMap<i64, PublicArticleCard> = loaded
            .into_iter()
            .map(|article| (article.id, present_article(article)))
            .collect();

        let ordered = ranked_ids.into_iter().filter_map(|id| by_id.remove(&id)).collect();

        return Ok(ordered);
    }

    let mut query = Article::query()
        .with(Article::category)
        .filter(Article::is_hidden.eq(false));

    if let Some(hero_id) = exclude_id {
        query = query.filter(Article::id.ne(hero_id));
    }

    let articles = query
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .limit(SIDEBAR_LIMIT)
        .get()
        .await?
        .into_iter()
        .map(present_article)
        .collect();

    Ok(articles)
}

pub async fn load_category_feed(
    slug: &str,
    source_filter: Option<&str>,
    offset: u64,
    limit: u64,
) -> laravel::Result<Option<CategoryFeedData>> {
    let Some(cat) = Category::first_where(Category::slug.eq(slug)).await? else {
        return Ok(None);
    };

    let cat_id = cat.id;
    let sources: Vec<String> = db::query!(
        "SELECT DISTINCT source_name
         FROM articles
         WHERE category_id = {cat_id} AND is_hidden = 0
         ORDER BY source_name ASC"
    )
    .select_as::<SourceNameRow>()
    .await?
    .into_iter()
    .map(|row| row.source_name)
    .collect();

    let mut query = Article::query()
        .with(Article::category)
        .filter(Article::is_hidden.eq(false) & Article::category_id.eq(cat_id));

    if let Some(source) = source_filter.map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(Article::source_name.eq(source));
    }

    let mut rows = query
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .offset(offset)
        .limit(limit + 1)
        .get()
        .await?;

    let has_more = rows.len() > limit as usize;
    if has_more {
        rows.truncate(limit as usize);
    }

    let articles = rows.into_iter().map(present_article).collect();

    Ok(Some(CategoryFeedData {
        category: CategoryNav {
            id: cat.id,
            name: cat.name,
            slug: cat.slug,
        },
        sources,
        articles,
        has_more,
    }))
}

pub async fn load_search_feed(raw_q: &str, offset: u64, limit: u64) -> laravel::Result<SearchFeedData> {
    let q = raw_q.trim();
    if q.is_empty() {
        return Ok(SearchFeedData {
            articles: Vec::new(),
            has_more: false,
            total: 0,
        });
    }

    let condition = Article::is_hidden.eq(false)
        & (Article::title.contains(q) | Article::summary.contains(q) | Article::content.contains(q));

    let total = Article::query().filter(condition.clone()).count().await?;

    let mut rows = Article::query()
        .with(Article::category)
        .filter(condition)
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .offset(offset)
        .limit(limit + 1)
        .get()
        .await?;

    let has_more = rows.len() > limit as usize;
    if has_more {
        rows.truncate(limit as usize);
    }

    let articles = rows.into_iter().map(present_article).collect();

    Ok(SearchFeedData {
        articles,
        has_more,
        total,
    })
}

pub async fn load_related_articles(
    category_id: i64,
    exclude_article_id: i64,
) -> laravel::Result<Vec<PublicArticleCard>> {
    let rows = Article::query()
        .with(Article::category)
        .filter(
            Article::is_hidden.eq(false) & Article::category_id.eq(category_id) & Article::id.ne(exclude_article_id),
        )
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .limit(3)
        .get()
        .await?;

    Ok(rows.into_iter().map(present_article).collect())
}

async fn resolve_hero_article() -> laravel::Result<Option<PublicArticleCard>> {
    if let Some(pinned) = Article::query()
        .with(Article::category)
        .filter(Article::is_hidden.eq(false) & Article::is_pinned.eq(true))
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .first()
        .await?
    {
        return Ok(Some(present_article(pinned)));
    }

    if let Some(with_thumb) = Article::query()
        .with(Article::category)
        .filter(Article::is_hidden.eq(false) & Article::thumbnail.is_not_null() & Article::thumbnail.ne(""))
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .first()
        .await?
    {
        return Ok(Some(present_article(with_thumb)));
    }

    let latest = Article::query()
        .with(Article::category)
        .filter(Article::is_hidden.eq(false))
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .first()
        .await?;

    Ok(latest.map(present_article))
}

pub fn present_article(article: Article) -> PublicArticleCard {
    let relative_time = format_relative_id(&article.published_at);
    let published_label = article
        .published_at
        .in_tz("Asia/Jakarta")
        .map(|z| z.format("%d %b %Y, %H:%M WIB"))
        .unwrap_or_else(|_| article.published_at.format("%d %b %Y, %H:%M UTC"));

    PublicArticleCard {
        id: article.id,
        title: article.title,
        slug: article.slug,
        summary: article.summary,
        thumbnail: article.thumbnail.filter(|t| !t.trim().is_empty()),
        source_name: article.source_name,
        author_name: article.author_name,
        category_name: article.category.name.clone(),
        category_slug: article.category.slug.clone(),
        relative_time,
        published_label,
        published_iso: article.published_at.to_string(),
        link: article.link,
        is_manual: article.is_manual,
        is_pinned: article.is_pinned,
        click_count: article.click_count,
    }
}

pub fn format_relative_id(ts: &Timestamp) -> String {
    let now_secs = laravel::now().timestamp().as_second();
    let diff = now_secs - ts.as_second();

    if diff < 60 {
        return "baru saja".to_string();
    }
    let minutes = diff / 60;
    if minutes < 60 {
        return format!("{minutes}m lalu");
    }
    let hours = minutes / 60;
    if hours < 24 {
        return format!("{hours}j lalu");
    }
    let days = hours / 24;
    format!("{days}h lalu")
}

/// Parse compact `id:epoch,id:epoch` recent click cookie and return (is_fresh_click, updated_cookie_value).
pub fn record_click_cooldown(raw_cookie: Option<&str>, article_id: i64, now_secs: i64) -> (bool, String) {
    let cooldown_secs = 300;
    let mut entries: Vec<(i64, i64)> = Vec::new();
    let mut seen_ids = HashSet::new();
    let mut already_viewed_recently = false;

    if let Some(raw) = raw_cookie {
        for part in raw.split(',') {
            let Some((id_str, ts_str)) = part.split_once(':') else {
                continue;
            };
            let (Ok(id), Ok(ts)) = (id_str.parse::<i64>(), ts_str.parse::<i64>()) else {
                continue;
            };
            if now_secs - ts < cooldown_secs && seen_ids.insert(id) {
                if id == article_id {
                    already_viewed_recently = true;
                }
                entries.push((id, ts));
            }
        }
    }

    if !already_viewed_recently {
        entries.push((article_id, now_secs));
    }

    if entries.len() > 20 {
        let drop_count = entries.len() - 20;
        entries.drain(0..drop_count);
    }

    let serialized = entries
        .into_iter()
        .map(|(id, ts)| format!("{id}:{ts}"))
        .collect::<Vec<_>>()
        .join(",");

    (!already_viewed_recently, serialized)
}
