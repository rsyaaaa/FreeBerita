use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Article, BlacklistedKeyword};
use crate::services::rss_sync::{build_blacklist_regexes, text_matches_blacklist};

#[derive(Serialize)]
struct KeywordRow {
    id: i64,
    keyword: String,
    created_at: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreKeyword {
    #[transform(lowercase)]
    #[validate(required, min_length(2), max_length(100))]
    pub keyword: String,
}

pub async fn index() -> laravel::Result<View> {
    let keywords: Vec<KeywordRow> = BlacklistedKeyword::query()
        .order_by(BlacklistedKeyword::created_at.desc())
        .order_by(BlacklistedKeyword::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|row| {
            let created_at = row
                .created_at
                .in_tz("Asia/Jakarta")
                .map(|z| z.format("%d %b %Y %H:%M WIB"))
                .unwrap_or_else(|_| row.created_at.format("%d %b %Y %H:%M UTC"));

            KeywordRow {
                id: row.id,
                keyword: row.keyword,
                created_at,
            }
        })
        .collect();

    Ok(view("admin.blacklist", data! { keywords }))
}

pub async fn store(Valid(input): Valid<StoreKeyword>) -> laravel::Result<Redirect> {
    let keyword = input.keyword.trim().to_lowercase();
    if keyword.is_empty() {
        invalid!(keyword => "Kata kunci tidak boleh kosong.");
    }

    if BlacklistedKeyword::query()
        .filter(BlacklistedKeyword::keyword.eq(&keyword))
        .exists()
        .await?
    {
        invalid!(keyword => "Kata kunci tersebut sudah ada di daftar blacklist.");
    }

    create!(BlacklistedKeyword { keyword: &keyword }).await?;

    // Immediately scan & hide existing RSS articles matching this new keyword...
    let patterns = build_blacklist_regexes(&[keyword]);
    let candidates = Article::query()
        .filter(Article::is_manual.eq(false) & Article::is_hidden.eq(false))
        .get()
        .await?;

    let matched_ids: Vec<i64> = candidates
        .into_iter()
        .filter(|article| {
            text_matches_blacklist(&article.title, &patterns) || text_matches_blacklist(&article.summary, &patterns)
        })
        .map(|article| article.id)
        .collect();

    let hidden_count = matched_ids.len();
    if !matched_ids.is_empty() {
        update!(Article::query().filter(Article::id.is_in(matched_ids)) {
            is_hidden: true,
            is_pinned: false,
        })
        .await?;
    }

    let message = if hidden_count > 0 {
        format!(
            "Kata kunci ditambahkan ke blacklist dan {} artikel RSS yang cocok langsung disembunyikan.",
            hidden_count
        )
    } else {
        "Kata kunci berhasil ditambahkan ke blacklist.".to_string()
    };

    Ok(Redirect::back().with("status", message))
}

pub async fn destroy(keyword: BlacklistedKeyword) -> laravel::Result<Redirect> {
    keyword.delete().await?;

    Ok(Redirect::back().with("status", "Kata kunci berhasil dihapus dari blacklist."))
}
