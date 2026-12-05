use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Article, Category, RssSource};

#[derive(Serialize)]
struct SourceRow {
    id: i64,
    name: String,
    rss_url: String,
    category_id: i64,
    category_name: String,
    is_active: bool,
    last_synced_at: String,
    last_status: String,
    last_error: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSource {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, url("http", "https"), max_length(500), unique(RssSource::rss_url))]
    pub rss_url: String,
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSource {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, url("http", "https"), max_length(500))]
    pub rss_url: String,
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub move_existing_articles: bool,
}

pub async fn index() -> laravel::Result<View> {
    let categories = Category::query().order_by(Category::sort_order).get().await?;
    let sources: Vec<SourceRow> = RssSource::query()
        .with(RssSource::category)
        .order_by(RssSource::category_id)
        .order_by(RssSource::name)
        .get()
        .await?
        .into_iter()
        .map(|src| {
            let synced = src
                .last_synced_at
                .map(|ts| {
                    ts.in_tz("Asia/Jakarta")
                        .map(|z| z.format("%d %b %Y %H:%M WIB"))
                        .unwrap_or_else(|_| ts.format("%d %b %Y %H:%M UTC"))
                })
                .unwrap_or_else(|| "Belum Sync".to_string());

            SourceRow {
                id: src.id,
                name: src.name,
                rss_url: src.rss_url,
                category_id: src.category_id,
                category_name: src.category.name.clone(),
                is_active: src.is_active,
                last_synced_at: synced,
                last_status: src.last_status.unwrap_or_else(|| "PENDING".to_string()),
                last_error: src.last_error,
            }
        })
        .collect();

    Ok(view("admin.sources", data! { sources, categories }))
}

pub async fn store(Valid(input): Valid<StoreSource>) -> laravel::Result<Redirect> {
    create!(RssSource {
        name: &input.name,
        rss_url: &input.rss_url,
        category_id: input.category_id,
        is_active: input.is_active,
    })
    .await?;

    Ok(Redirect::back().with("status", "Sumber RSS berhasil ditambahkan."))
}

pub async fn update(mut source: RssSource, Valid(input): Valid<UpdateSource>) -> laravel::Result<Redirect> {
    if RssSource::query()
        .filter(RssSource::rss_url.eq(&input.rss_url) & RssSource::id.ne(source.id))
        .exists()
        .await?
    {
        invalid!(rss_url => "URL RSS ini sudah terdaftar pada sumber lain.");
    }

    let old_name = source.name.clone();
    let old_category_id = source.category_id;

    update!(source {
        name: &input.name,
        rss_url: &input.rss_url,
        category_id: input.category_id,
        is_active: input.is_active,
    })
    .await?;

    if input.move_existing_articles && old_category_id != input.category_id {
        update!(Article::query().filter(Article::source_name.eq(&old_name) & Article::is_manual.eq(false)) {
            category_id: input.category_id,
            source_name: &input.name,
        })
        .await?;
    } else if old_name != input.name {
        update!(Article::query().filter(Article::source_name.eq(&old_name) & Article::is_manual.eq(false)) {
            source_name: &input.name,
        })
        .await?;
    }

    Ok(Redirect::back().with("status", "Sumber RSS berhasil diperbarui."))
}

pub async fn toggle(mut source: RssSource) -> laravel::Result<Redirect> {
    let next_state = !source.is_active;
    update!(source { is_active: next_state }).await?;

    let msg = if next_state {
        "Sumber RSS diaktifkan."
    } else {
        "Sumber RSS dinonaktifkan."
    };

    Ok(Redirect::back().with("status", msg))
}

pub async fn destroy(source: RssSource) -> laravel::Result<Redirect> {
    source.delete().await?;

    Ok(Redirect::back().with("status", "Sumber RSS berhasil dihapus."))
}
