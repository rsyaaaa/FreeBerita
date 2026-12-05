use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Article, Category, RssSource};

#[derive(Serialize)]
struct CategoryRow {
    id: i64,
    name: String,
    slug: String,
    sort_order: i32,
    rss_sources_count: u64,
    articles_count: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCategory {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(max_length(120))]
    pub slug: Option<String>,
    #[validate(min_value(0), max_value(999))]
    pub sort_order: Option<i32>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCategory {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(120))]
    pub slug: String,
    #[validate(min_value(0), max_value(999))]
    pub sort_order: Option<i32>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DestroyCategory {
    pub reassign_to_category_id: Option<i64>,
}

pub async fn index() -> laravel::Result<View> {
    let raw_categories = Category::query()
        .with_count((Category::rss_sources, Category::articles))
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;

    let categories: Vec<CategoryRow> = raw_categories
        .into_iter()
        .map(|cat| CategoryRow {
            id: cat.id,
            name: cat.name,
            slug: cat.slug,
            sort_order: cat.sort_order,
            rss_sources_count: cat.rss_sources.count(),
            articles_count: cat.articles.count(),
        })
        .collect();

    Ok(view("admin.categories", data! { categories }))
}

pub async fn store(Valid(input): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    let raw_slug = input
        .slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&input.name);
    let slug = raw_slug.ascii().slug();

    if slug.is_empty() {
        invalid!(slug => "Slug kategori tidak valid.");
    }

    if Category::query().filter(Category::slug.eq(&slug)).exists().await? {
        invalid!(slug => "Slug kategori sudah digunakan.");
    }

    let next_order = match input.sort_order {
        Some(order) => order,
        None => {
            let max_order = Category::query()
                .order_by(Category::sort_order.desc())
                .value(Category::sort_order)
                .await?
                .unwrap_or(0);
            max_order + 1
        }
    };

    create!(Category {
        name: &input.name,
        slug: slug,
        sort_order: next_order,
    })
    .await?;

    Ok(Redirect::back().with("status", "Kategori baru berhasil ditambahkan."))
}

pub async fn update(mut category: Category, Valid(input): Valid<UpdateCategory>) -> laravel::Result<Redirect> {
    let slug = input.slug.ascii().slug();
    if slug.is_empty() {
        invalid!(slug => "Slug kategori tidak valid.");
    }

    if Category::query()
        .filter(Category::slug.eq(&slug) & Category::id.ne(category.id))
        .exists()
        .await?
    {
        invalid!(slug => "Slug kategori sudah digunakan kategori lain.");
    }

    let sort_order = input.sort_order.unwrap_or(category.sort_order);

    update!(category {
        name: &input.name,
        slug: slug,
        sort_order: sort_order,
    })
    .await?;

    Ok(Redirect::back().with("status", "Kategori berhasil diperbarui."))
}

pub async fn destroy(category: Category, Valid(input): Valid<DestroyCategory>) -> laravel::Result<Redirect> {
    let sources_count = RssSource::query()
        .filter(RssSource::category_id.eq(category.id))
        .count()
        .await?;
    let articles_count = Article::query()
        .filter(Article::category_id.eq(category.id))
        .count()
        .await?;

    if sources_count > 0 || articles_count > 0 {
        let Some(target_id) = input.reassign_to_category_id else {
            return Ok(Redirect::back().with(
                "error",
                format!(
                    "Kategori '{}' masih memiliki {} sumber RSS dan {} artikel. Pilih kategori tujuan pemindahan terlebih dahulu sebelum menghapus.",
                    category.name, sources_count, articles_count
                ),
            ));
        };

        if target_id == category.id {
            return Ok(Redirect::back().with(
                "error",
                "Kategori tujuan pemindahan harus berbeda dari kategori yang akan dihapus.",
            ));
        }

        let target = Category::find(target_id).await?;
        if target.is_none() {
            return Ok(Redirect::back().with("error", "Kategori tujuan pemindahan tidak ditemukan."));
        }

        let old_id = category.id;
        db::transaction(async move |_| {
            update!(RssSource::query().filter(RssSource::category_id.eq(old_id)) {
                category_id: target_id,
            })
            .await?;

            update!(Article::query().filter(Article::category_id.eq(old_id)) {
                category_id: target_id,
            })
            .await?;

            Category::query().filter(Category::id.eq(old_id)).delete().await?;

            Ok(())
        })
        .await?;

        return Ok(Redirect::back().with(
            "status",
            "Sumber RSS & artikel dipindahkan dan kategori berhasil dihapus.",
        ));
    }

    category.delete().await?;

    Ok(Redirect::back().with("status", "Kategori berhasil dihapus."))
}
