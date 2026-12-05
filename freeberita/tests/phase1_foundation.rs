use app::models::{Admin, Article, ArticleClick, BlacklistedKeyword, Category, RssSource};
use app::seeders;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn phase1_seeders_populate_admins_categories_and_rss_sources(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let admins = Admin::query().order_by(Admin::username).get().await?;
    assert_eq!(admins.len(), 2);
    assert_eq!(admins[0].username, "rasky");
    assert_eq!(admins[1].username, "rasya");
    assert!(hash::check("12345", &admins[0].password).await);
    assert!(hash::check("12345", &admins[1].password).await);

    let categories = Category::query().order_by(Category::sort_order).get().await?;
    assert_eq!(categories.len(), 7);
    assert_eq!(categories[0].slug, "nasional-politik");
    assert_eq!(categories[6].slug, "gaya-hidup");

    let sources = RssSource::query().with(RssSource::category).get().await?;
    assert_eq!(sources.len(), 17);
    assert!(sources.iter().all(|source| source.is_active));

    Ok(())
}

#[laravel::test]
async fn phase1_seeders_are_idempotent(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admins).await;
    app.seed(seeders::categories).await;
    app.seed(seeders::rss_sources).await;

    seeders::admins().await?;
    seeders::categories().await?;
    seeders::rss_sources().await?;

    assert_eq!(Admin::query().count().await?, 2);
    assert_eq!(Category::query().count().await?, 7);
    assert_eq!(RssSource::query().count().await?, 17);

    Ok(())
}

#[laravel::test]
async fn phase1_articles_clicks_and_blacklist_models_work(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let admin = Admin::query()
        .filter(Admin::username.eq("rasya"))
        .first_or_fail()
        .await?;
    let category = Category::query()
        .filter(Category::slug.eq("teknologi"))
        .first_or_fail()
        .await?;

    let article = create!(Article {
        title: "Peluncuran Laravel Rust",
        slug: "peluncuran-laravel-rust",
        summary: "Framework full-stack Rust resmi hadir.",
        content: Some("Isi lengkap berita manual.".to_string()),
        source_name: "Redaksi FreeBerita",
        author_name: Some("Rasya".to_string()),
        category_id: category.id,
        admin_id: Some(admin.id),
        published_at: laravel::now(),
        is_manual: true,
    })
    .await?;

    assert_eq!(article.click_count, 0);
    assert!(article.is_manual);
    assert!(!article.is_hidden);

    create!(ArticleClick { article_id: article.id }).await?;

    create!(BlacklistedKeyword { keyword: "judi" }).await?;

    assert_eq!(ArticleClick::query().count().await?, 1);
    assert_eq!(BlacklistedKeyword::query().count().await?, 1);

    Ok(())
}
