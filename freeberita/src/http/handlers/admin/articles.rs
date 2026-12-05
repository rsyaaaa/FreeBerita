use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;
use serde_json::json;

use crate::models::{Admin, Article, Category};
use crate::services::thumbnails::{
    delete_local_thumbnail_if_owned, store_uploaded_thumbnail, validate_pasted_image_url,
};

#[derive(Serialize)]
struct ArticleRow {
    id: i64,
    title: String,
    source_name: String,
    author_name: Option<String>,
    category_name: String,
    published_at: String,
    is_manual: bool,
    is_pinned: bool,
    is_hidden: bool,
    click_count: i64,
}

#[laravel::query]
#[derive(Serialize)]
pub struct ArticleFilters {
    pub category_id: Option<i64>,
    #[default]
    pub source_type: String,
    #[default]
    pub status: String,
    #[default]
    pub q: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreManualArticle {
    #[validate(required, max_length(240))]
    pub title: String,
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    #[validate(required, max_length(1000))]
    pub summary: String,
    #[validate(required)]
    pub content: String,
    #[validate(max_length(100))]
    pub author_name: Option<String>,
    #[validate(one_of("url", "upload", "none"))]
    pub thumbnail_mode: Option<String>,
    #[validate(max_length(1000))]
    pub thumbnail_url: Option<String>,
    #[validate(max_kilobytes(5120))]
    pub thumbnail_file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateManualArticle {
    #[validate(required, max_length(240))]
    pub title: String,
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    #[validate(required, max_length(1000))]
    pub summary: String,
    #[validate(required)]
    pub content: String,
    #[validate(max_length(100))]
    pub author_name: Option<String>,
    #[validate(one_of("keep", "url", "upload", "none"))]
    pub thumbnail_mode: Option<String>,
    #[validate(max_length(1000))]
    pub thumbnail_url: Option<String>,
    #[validate(max_kilobytes(5120))]
    pub thumbnail_file: Option<UploadedFile>,
}

pub async fn index(Query(filters): Query<ArticleFilters>) -> laravel::Result<View> {
    let categories = Category::query().order_by(Category::sort_order).get().await?;

    let mut query = Article::query().with(Article::category);

    if let Some(cat_id) = filters.category_id {
        query = query.filter(Article::category_id.eq(cat_id));
    }

    match filters.source_type.as_str() {
        "manual" => query = query.filter(Article::is_manual.eq(true)),
        "rss" => query = query.filter(Article::is_manual.eq(false)),
        _ => {}
    }

    match filters.status.as_str() {
        "pinned" => query = query.filter(Article::is_pinned.eq(true)),
        "hidden" => query = query.filter(Article::is_hidden.eq(true)),
        "visible" => query = query.filter(Article::is_hidden.eq(false)),
        _ => {}
    }

    let q_trimmed = filters.q.trim();
    if !q_trimmed.is_empty() {
        query = query.filter(Article::title.contains(q_trimmed) | Article::summary.contains(q_trimmed));
    }

    let paginator = query
        .order_by(Article::is_pinned.desc())
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .paginate(20)
        .await?;

    let pagination_meta = json!({
        "current_page": paginator.current_page(),
        "last_page": paginator.last_page(),
        "total": paginator.total(),
        "prev_url": paginator.previous_page_url(),
        "next_url": paginator.next_page_url(),
    });

    let articles: Vec<ArticleRow> = paginator
        .items()
        .iter()
        .map(|article| {
            let published_at = article
                .published_at
                .in_tz("Asia/Jakarta")
                .map(|z| z.format("%d %b %Y %H:%M"))
                .unwrap_or_else(|_| article.published_at.format("%d %b %Y %H:%M"));

            ArticleRow {
                id: article.id,
                title: article.title.clone(),
                source_name: article.source_name.clone(),
                author_name: article.author_name.clone(),
                category_name: article.category.name.clone(),
                published_at,
                is_manual: article.is_manual,
                is_pinned: article.is_pinned,
                is_hidden: article.is_hidden,
                click_count: article.click_count,
            }
        })
        .collect();

    Ok(view(
        "admin.articles",
        data! {
            articles,
            categories,
            filters,
            pagination_meta,
        },
    ))
}

pub async fn create_form(Authenticated(admin): Authenticated<Admin>) -> laravel::Result<View> {
    let categories = Category::query().order_by(Category::sort_order).get().await?;
    let default_author = admin.display_name.unwrap_or_else(|| "Redaksi FreeBerita".to_string());

    Ok(view(
        "admin.article_form",
        data! {
            categories,
            default_author,
            is_edit => false,
        },
    ))
}

pub async fn store(
    Authenticated(admin): Authenticated<Admin>,
    Valid(input): Valid<StoreManualArticle>,
) -> laravel::Result<Redirect> {
    let mode = input.thumbnail_mode.as_deref().unwrap_or("none");
    let thumbnail = resolve_thumbnail(
        mode,
        input.thumbnail_url.as_deref(),
        input.thumbnail_file.as_ref(),
        None,
    )
    .await?;

    let author_name = input
        .author_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| admin.display_name.clone())
        .unwrap_or_else(|| "Redaksi FreeBerita".to_string());

    let slug = build_article_slug(&input.title);

    create!(Article {
        title: &input.title,
        slug: slug,
        link: None::<String>,
        summary: &input.summary,
        content: Some(input.content),
        thumbnail: thumbnail,
        source_name: "Redaksi FreeBerita",
        author_name: Some(author_name),
        category_id: input.category_id,
        admin_id: Some(admin.id),
        published_at: laravel::now().timestamp(),
        is_manual: true,
        is_pinned: false,
        is_hidden: false,
    })
    .await?;

    Ok(redirect!(index).with("status", "Berita manual berhasil diterbitkan."))
}

pub async fn edit(article: Article) -> laravel::Result<View> {
    if !article.is_manual {
        laravel::abort!(404);
    }

    let categories = Category::query().order_by(Category::sort_order).get().await?;
    let default_author = article
        .author_name
        .clone()
        .unwrap_or_else(|| "Redaksi FreeBerita".to_string());

    Ok(view(
        "admin.article_form",
        data! {
            article,
            categories,
            default_author,
            is_edit => true,
        },
    ))
}

pub async fn update(mut article: Article, Valid(input): Valid<UpdateManualArticle>) -> laravel::Result<Redirect> {
    if !article.is_manual {
        laravel::abort!(404);
    }

    let old_thumbnail = article.thumbnail.clone();
    let mode = input.thumbnail_mode.as_deref().unwrap_or("keep");
    let new_thumbnail = resolve_thumbnail(
        mode,
        input.thumbnail_url.as_deref(),
        input.thumbnail_file.as_ref(),
        old_thumbnail.as_deref(),
    )
    .await?;

    if old_thumbnail != new_thumbnail {
        delete_local_thumbnail_if_owned(old_thumbnail.as_deref()).await;
    }

    let author_name = input
        .author_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| article.author_name.clone())
        .unwrap_or_else(|| "Redaksi FreeBerita".to_string());

    let slug = build_article_slug(&input.title);

    update!(article {
        title: &input.title,
        slug: slug,
        summary: &input.summary,
        content: Some(input.content),
        thumbnail: new_thumbnail,
        author_name: Some(author_name),
        category_id: input.category_id,
    })
    .await?;

    Ok(redirect!(index).with("status", "Berita manual berhasil diperbarui."))
}

pub async fn destroy(article: Article) -> laravel::Result<Redirect> {
    if !article.is_manual {
        return Ok(Redirect::back().with(
            "error",
            "Artikel hasil RSS tidak dapat dihapus manual; gunakan tombol Hide untuk menyembunyikannya.",
        ));
    }

    let old_thumb = article.thumbnail.clone();
    article.delete().await?;
    delete_local_thumbnail_if_owned(old_thumb.as_deref()).await;

    Ok(Redirect::back().with("status", "Berita manual berhasil dihapus."))
}

async fn resolve_thumbnail(
    mode: &str,
    pasted_url: Option<&str>,
    uploaded_file: Option<&UploadedFile>,
    existing: Option<&str>,
) -> laravel::Result<Option<String>> {
    match mode {
        "keep" => Ok(existing.map(str::to_string)),
        "none" => Ok(None),
        "url" => {
            let Some(raw) = pasted_url else {
                invalid!(thumbnail_url => "Masukkan URL gambar jika memilih mode Paste URL.");
            };
            match validate_pasted_image_url(raw) {
                Ok(url) => Ok(Some(url)),
                Err(msg) => invalid!(thumbnail_url => msg.to_string()),
            }
        }
        "upload" => {
            let Some(file) = uploaded_file else {
                invalid!(thumbnail_file => "Pilih file gambar untuk diunggah.");
            };
            match store_uploaded_thumbnail(file).await? {
                Ok(path) => Ok(Some(path)),
                Err(msg) => invalid!(thumbnail_file => msg.to_string()),
            }
        }
        _ => Ok(None),
    }
}

fn build_article_slug(title: &str) -> String {
    let slug = title.ascii().slug();
    let trimmed: String = slug.chars().take(180).collect();
    if trimmed.is_empty() {
        "berita".to_string()
    } else {
        trimmed
    }
}
