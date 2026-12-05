use app::models::{Article, ArticleClick, Category};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn phase4_homepage_excludes_hero_and_switches_terkini_terpopuler(app: Application) -> laravel::Result<()> {
    app.seed(seeders::categories).await;

    let tech = Category::first_where(Category::slug.eq("teknologi")).await?.unwrap();
    let now = laravel::now();

    let hero = create!(Article {
        title: "HERO_UNIK_PINNED",
        slug: "hero-unik-pinned",
        link: Some("https://news.test/hero".to_string()),
        summary: "Ringkasan hero utama.",
        thumbnail: Some("https://cdn.news.test/hero.jpg".to_string()),
        source_name: "Antara News Tekno",
        category_id: tech.id,
        published_at: now.minus(3.hours()).timestamp(),
        is_pinned: true,
    })
    .await?;

    let recent = create!(Article {
        title: "BERITA_TERBARU_SIDEBAR",
        slug: "berita-terbaru-sidebar",
        link: Some("https://news.test/recent".to_string()),
        summary: "Berita sangat baru.",
        source_name: "CNN Indonesia Teknologi",
        category_id: tech.id,
        published_at: now.minus(10.minutes()).timestamp(),
    })
    .await?;

    let viral_48h = create!(Article {
        title: "BERITA_VIRAL_48_JAM",
        slug: "berita-viral-48-jam",
        link: Some("https://news.test/viral".to_string()),
        summary: "Banyak dibaca hari ini.",
        source_name: "CNBC Indonesia Tech",
        category_id: tech.id,
        published_at: now.minus(12.hours()).timestamp(),
        click_count: 5,
    })
    .await?;

    let old_popular = create!(Article {
        title: "BERITA_LAMA_BANYAK_KLIK",
        slug: "berita-lama-banyak-klik",
        link: Some("https://news.test/old-pop".to_string()),
        summary: "Klik tinggi minggu lalu tapi sepi 48 jam terakhir.",
        source_name: "Tempo",
        category_id: tech.id,
        published_at: now.minus(4.days()).timestamp(),
        click_count: 99,
    })
    .await?;

    // Give viral_48h two recent clicks within 48h, and old_popular one stale click > 48h ago...
    for _ in 0..2 {
        create!(ArticleClick {
            article_id: viral_48h.id,
            clicked_at: now.minus(2.hours()).timestamp(),
        })
        .await?;
    }
    create!(ArticleClick {
        article_id: old_popular.id,
        clicked_at: now.minus(72.hours()).timestamp(),
    })
    .await?;

    // Hidden article must never appear...
    create!(Article {
        title: "BERITA_HIDDEN_RAHASIA",
        slug: "berita-hidden",
        link: Some("https://news.test/hidden".to_string()),
        summary: "Tersembunyi.",
        source_name: "Antara",
        category_id: tech.id,
        published_at: now.timestamp(),
        is_hidden: true,
    })
    .await?;

    let html = app
        .get("/")
        .await
        .assert_ok()
        .assert_see("FREEBERITA")
        .assert_see("favicon.svg")
        .assert_see("Utama")
        .assert_see("HERO_UNIK_PINNED")
        .assert_see("BERITA_TERBARU_SIDEBAR")
        .assert_dont_see("BERITA_HIDDEN_RAHASIA")
        .text();

    app.get("/favicon.svg").await.assert_ok();
    app.get("/favicon.ico").await.assert_ok();

    // Ensure TERKINI & TERPOPULER only appear once (inside the sidebar, not duplicated in navbar)...
    assert_eq!(html.matches("TERKINI").count(), 1);
    assert_eq!(html.matches("TERPOPULER").count(), 1);

    // Hero title must not appear anywhere after the hero card (sidebar or category grids)...
    let (_, rest_of_page) = html
        .split_once("<aside class=\"vb-sidebar-box\">")
        .expect("sidebar present");
    assert!(!rest_of_page.contains("HERO_UNIK_PINNED"));
    let _ = recent;

    // API feed for TERPOPULER must put viral_48h first (despite lower lifetime click_count)...
    let pop_res = app
        .get(format!("/api/public/feed?tab=terpopuler&exclude_id={}", hero.id))
        .await
        .assert_ok()
        .json();

    let first_id = pop_res["articles"][0]["id"].as_i64().unwrap();
    assert_eq!(first_id, viral_48h.id);

    Ok(())
}

#[laravel::test]
async fn phase4_category_filter_and_load_more_batch_work(app: Application) -> laravel::Result<()> {
    app.seed(seeders::categories).await;

    let tech = Category::first_where(Category::slug.eq("teknologi")).await?.unwrap();
    let now = laravel::now();

    for i in 1..=14 {
        let source = if i % 2 == 0 {
            "Antara News Tekno"
        } else {
            "CNN Indonesia Teknologi"
        };
        create!(Article {
            title: format!("Artikel Tekno {i:02}"),
            slug: format!("artikel-tekno-{i:02}"),
            link: Some(format!("https://news.test/tekno-{i}")),
            summary: format!("Ringkasan tekno {i}"),
            source_name: source,
            category_id: tech.id,
            published_at: now.minus((i as i64).minutes()).timestamp(),
        })
        .await?;
    }

    app.get("/kategori/tidak-ada").await.assert_not_found();

    app.get("/kategori/teknologi")
        .await
        .assert_ok()
        .assert_see("Artikel Tekno 01")
        .assert_see("Artikel Tekno 12")
        .assert_dont_see("Artikel Tekno 13")
        .assert_see("MUAT LEBIH BANYAK");

    app.get("/kategori/teknologi?source=Antara%20News%20Tekno")
        .await
        .assert_ok()
        .assert_see("Artikel Tekno 02")
        .assert_dont_see("Artikel Tekno 01");

    let more = app
        .get("/api/public/articles?category=teknologi&offset=12")
        .await
        .assert_ok()
        .json();

    assert_eq!(more["articles"].as_array().unwrap().len(), 2);
    assert_eq!(more["has_more"], false);

    Ok(())
}

#[laravel::test]
async fn phase4_preview_tracks_clicks_with_cooldown_and_renders_rss_vs_manual(app: Application) -> laravel::Result<()> {
    app.seed(seeders::categories).await;

    let tech = Category::first_where(Category::slug.eq("teknologi")).await?.unwrap();
    let now = laravel::now();

    let rss_article = create!(Article {
        title: "Berita RSS Nasional",
        slug: "berita-rss-nasional",
        link: Some("https://media.test/berita-asli".to_string()),
        summary: "Ringkasan berita dari RSS.",
        source_name: "Tempo Nasional",
        category_id: tech.id,
        published_at: now.timestamp(),
        is_manual: false,
    })
    .await?;

    let manual_article = create!(Article {
        title: "Opini Editorial FreeBerita",
        slug: "opini-editorial-freeberita",
        summary: "Pembuka opini redaksi.",
        content: Some("## Analisis\n\nIsi **lengkap** dengan <script>alert(1)</script> aman.".to_string()),
        source_name: "Redaksi FreeBerita",
        author_name: Some("Rasya".to_string()),
        category_id: tech.id,
        published_at: now.minus(5.minutes()).timestamp(),
        is_manual: true,
    })
    .await?;

    let hidden_article = create!(Article {
        title: "Hidden Preview",
        slug: "hidden-preview",
        link: Some("https://media.test/hidden".to_string()),
        summary: "Hidden",
        source_name: "Tempo",
        category_id: tech.id,
        published_at: now.timestamp(),
        is_hidden: true,
    })
    .await?;

    app.get(format!("/preview/{}", hidden_article.id))
        .await
        .assert_not_found();

    // Prefetch request must NOT increment clicks...
    app.get(format!("/preview/{}", rss_article.id))
        .header("sec-purpose", "prefetch")
        .await
        .assert_ok();
    assert_eq!(rss_article.fresh().await?.unwrap().click_count, 0);

    // First real visit increments click_count + creates ArticleClick row...
    let first_visit = app.get(format!("/preview/{}", rss_article.id)).await;

    first_visit
        .assert_ok()
        .assert_see("BACA SELENGKAPNYA DI TEMPO NASIONAL")
        .assert_see("https://media.test/berita-asli")
        .assert_see("Opini Editorial FreeBerita");

    assert_eq!(rss_article.fresh().await?.unwrap().click_count, 1);
    assert_eq!(ArticleClick::query().count().await?, 1);

    // Immediate revisit with cooldown cookie does NOT double-count...
    app.get(format!("/preview/{}", rss_article.id))
        .with_cookies_from(&first_visit)
        .await
        .assert_ok();
    assert_eq!(rss_article.fresh().await?.unwrap().click_count, 1);

    // Manual article renders safe HTML content & author, without external media CTA...
    let manual_html = app
        .get(format!("/preview/{}", manual_article.id))
        .await
        .assert_ok()
        .assert_see("Rasya")
        .assert_see("<strong>lengkap</strong>")
        .assert_dont_see("BACA SELENGKAPNYA DI")
        .text();

    assert!(!manual_html.contains("<script>alert(1)</script>"));
    assert!(manual_html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));

    Ok(())
}

#[laravel::test]
async fn phase4_search_and_bookmark_pages_render_cleanly(app: Application) -> laravel::Result<()> {
    app.seed(seeders::categories).await;

    let tech = Category::first_where(Category::slug.eq("teknologi")).await?.unwrap();
    let now = laravel::now();

    create!(Article {
        title: "Terobosan Baterai Solid State",
        slug: "terobosan-baterai-solid-state",
        link: Some("https://news.test/baterai".to_string()),
        summary: "Riset energi terbaru.",
        source_name: "Antara",
        category_id: tech.id,
        published_at: now.timestamp(),
    })
    .await?;

    create!(Article {
        title: "Baterai Tersembunyi",
        slug: "baterai-tersembunyi",
        link: Some("https://news.test/baterai-hidden".to_string()),
        summary: "Tidak boleh muncul di hasil cari.",
        source_name: "Antara",
        category_id: tech.id,
        published_at: now.timestamp(),
        is_hidden: true,
    })
    .await?;

    app.get("/search?q=Baterai")
        .await
        .assert_ok()
        .assert_see("Terobosan Baterai Solid State")
        .assert_dont_see("Baterai Tersembunyi");

    app.get("/bookmark")
        .await
        .assert_ok()
        .assert_see("Bookmark Saya")
        .assert_see("bookmark-list-container");

    Ok(())
}
