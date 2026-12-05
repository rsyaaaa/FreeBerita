use app::models::{Article, ArticleClick, BlacklistedKeyword, Category, RssSource};
use app::seeders;
use app::services::rss_sync::{self, is_valid_non_gif_image_url, sanitize_html_to_text};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn rfc2822_days_ago(days: i64) -> String {
    let dt = if days >= 0 {
        laravel::now().minus(days.days())
    } else {
        laravel::now().plus((-days).days())
    };
    dt.format("%a, %d %b %Y %H:%M:%S +0000")
}

#[laravel::test]
fn phase2_sanitize_and_image_url_filters_work() {
    let clean =
        sanitize_html_to_text("<p>Harga <b>BBM</b> &amp; pangan<br/>turun hari ini.</p><script>alert(1)</script>");
    assert_eq!(clean, "Harga BBM & pangan turun hari ini.");

    assert!(is_valid_non_gif_image_url(
        "https://cdn.example.com/news/photo.jpg?w=800"
    ));
    assert!(is_valid_non_gif_image_url("https://cdn.example.com/news/photo.webp"));
    assert!(!is_valid_non_gif_image_url("https://cdn.example.com/anim.gif"));
    assert!(!is_valid_non_gif_image_url(
        "https://cdn.example.com/anim.GIF?size=large"
    ));
    assert!(!is_valid_non_gif_image_url("https://cdn.example.com/img?format=gif"));
    assert!(!is_valid_non_gif_image_url("ftp://example.com/photo.jpg"));
}

#[laravel::test]
async fn phase2_sync_handles_error_isolation_normalization_blacklist_and_dedup(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::categories).await;

    let tech = Category::query()
        .filter(Category::slug.eq("teknologi"))
        .first_or_fail()
        .await?;

    let src_403 = create!(RssSource {
        name: "Blocked Media",
        rss_url: "https://blocked.test/rss.xml",
        category_id: tech.id,
        is_active: true,
    })
    .await?;

    let src_timeout = create!(RssSource {
        name: "Timeout Media",
        rss_url: "https://timeout.test/rss.xml",
        category_id: tech.id,
        is_active: true,
    })
    .await?;

    let src_bad_xml = create!(RssSource {
        name: "Broken XML Media",
        rss_url: "https://broken.test/rss.xml",
        category_id: tech.id,
        is_active: true,
    })
    .await?;

    let src_valid = create!(RssSource {
        name: "Valid Tech Media",
        rss_url: "https://valid.test/rss.xml",
        category_id: tech.id,
        is_active: true,
    })
    .await?;

    let src_atom = create!(RssSource {
        name: "Valid Atom Media",
        rss_url: "https://atom.test/feed.atom",
        category_id: tech.id,
        is_active: true,
    })
    .await?;

    let src_inactive = create!(RssSource {
        name: "Inactive Media",
        rss_url: "https://inactive.test/rss.xml",
        category_id: tech.id,
        is_active: false,
    })
    .await?;

    create!(BlacklistedKeyword { keyword: "promo" }).await?;

    let fresh_date = rfc2822_days_ago(0);
    let old_date = rfc2822_days_ago(10);

    let valid_rss = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:media="http://search.yahoo.com/mrss/">
  <channel>
    <title>Valid Tech</title>
    <link>https://valid.test</link>
    <description>Tech news</description>
    <item>
      <title>Rilis Resmi Rust &amp; Laravel</title>
      <link>https://valid.test/artikel-1</link>
      <description><![CDATA[<p>Framework baru hadir <strong>cepat</strong>.</p>]]></description>
      <pubDate>{fresh_date}</pubDate>
      <media:content url="https://cdn.valid.test/anim.gif" type="image/gif" />
      <media:thumbnail url="https://cdn.valid.test/hero.jpg" />
    </item>
    <item>
      <title>Promosi Jabatan Direktur Teknologi</title>
      <link>https://valid.test/artikel-2</link>
      <description>Kenaikan jabatan bukan iklan.</description>
    </item>
    <item>
      <title>Promo Diskon Gadget Akhir Tahun</title>
      <link>https://valid.test/artikel-promo</link>
      <description>Penawaran terbatas.</description>
      <pubDate>{fresh_date}</pubDate>
    </item>
    <item>
      <title>Berita Lama 10 Hari Lalu</title>
      <link>https://valid.test/artikel-lama</link>
      <description>Harus dilewati saat sync.</description>
      <pubDate>{old_date}</pubDate>
    </item>
  </channel>
</rss>"#
    );

    let atom_feed = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Atom Feed</title>
  <id>urn:uuid:atom-feed</id>
  <entry>
    <title>Inovasi AI Lokal</title>
    <link href="https://atom.test/ai-lokal" />
    <id>urn:uuid:entry-1</id>
    <summary type="html">&lt;img src="https://cdn.atom.test/banner.gif" /&gt;&lt;img src="https://cdn.atom.test/cover.webp" /&gt;&lt;p&gt;Ringkasan bersih Atom.&lt;/p&gt;</summary>
  </entry>
</feed>"#;

    let _http = client::fake()
        .with("blocked.test/*", 403)
        .with("timeout.test/*", client::failed_connection())
        .with("broken.test/*", "<rss><broken")
        .with("valid.test/*", valid_rss)
        .with("atom.test/*", atom_feed)
        .with("inactive.test/*", 500);

    let report = rss_sync::sync_all_sources().await?;

    assert_eq!(report.sources_checked, 5);
    assert_eq!(report.sources_succeeded, 2);
    assert_eq!(report.sources_failed, 3);
    assert_eq!(report.articles_inserted, 3);
    assert_eq!(report.articles_skipped, 2);

    let s_403 = src_403.fresh().await?.unwrap();
    assert_eq!(s_403.last_status.as_deref(), Some("ERROR"));
    assert!(s_403.last_error.as_deref().unwrap_or("").contains("403"));

    let s_timeout = src_timeout.fresh().await?.unwrap();
    assert_eq!(s_timeout.last_status.as_deref(), Some("ERROR"));

    let s_bad = src_bad_xml.fresh().await?.unwrap();
    assert_eq!(s_bad.last_status.as_deref(), Some("ERROR"));

    let s_valid = src_valid.fresh().await?.unwrap();
    assert_eq!(s_valid.last_status.as_deref(), Some("SUCCESS"));
    assert!(s_valid.last_error.is_none());

    let s_atom = src_atom.fresh().await?.unwrap();
    assert_eq!(s_atom.last_status.as_deref(), Some("SUCCESS"));

    let s_inactive = src_inactive.fresh().await?.unwrap();
    assert!(s_inactive.last_synced_at.is_none());

    let a1 = Article::query()
        .filter(Article::link.eq("https://valid.test/artikel-1"))
        .first_or_fail()
        .await?;
    assert_eq!(a1.title, "Rilis Resmi Rust & Laravel");
    assert_eq!(a1.summary, "Framework baru hadir cepat.");
    assert_eq!(a1.thumbnail.as_deref(), Some("https://cdn.valid.test/hero.jpg"));

    let a2 = Article::query()
        .filter(Article::link.eq("https://valid.test/artikel-2"))
        .first_or_fail()
        .await?;
    assert_eq!(a2.title, "Promosi Jabatan Direktur Teknologi");

    let a3 = Article::query()
        .filter(Article::link.eq("https://atom.test/ai-lokal"))
        .first_or_fail()
        .await?;
    assert_eq!(a3.summary, "Ringkasan bersih Atom.");
    assert_eq!(a3.thumbnail.as_deref(), Some("https://cdn.atom.test/cover.webp"));

    // Second sync should deduplicate everything cleanly...
    let second_report = rss_sync::sync_all_sources().await?;
    assert_eq!(second_report.articles_inserted, 0);
    assert_eq!(Article::query().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn phase2_cleanup_respects_retention_and_exceptions(app: Application) -> laravel::Result<()> {
    app.seed(seeders::categories).await;

    let category = Category::query().first_or_fail().await?;
    let now = laravel::now();
    let days_8_ago = now.minus(8.days()).timestamp();
    let days_31_ago = now.minus(31.days()).timestamp();
    let days_2_ago = now.minus(2.days()).timestamp();
    let hours_50_ago = now.minus(50.hours()).timestamp();
    let hours_10_ago = now.minus(10.hours()).timestamp();

    let expired_rss = create!(Article {
        title: "Expired RSS",
        slug: "expired-rss",
        link: Some("https://example.com/expired".to_string()),
        summary: "Old news",
        source_name: "Test",
        category_id: category.id,
        published_at: days_8_ago,
        is_manual: false,
        is_pinned: false,
        is_hidden: false,
    })
    .await?;

    let fresh_rss = create!(Article {
        title: "Fresh RSS",
        slug: "fresh-rss",
        link: Some("https://example.com/fresh".to_string()),
        summary: "Fresh news",
        source_name: "Test",
        category_id: category.id,
        published_at: days_2_ago,
        is_manual: false,
        is_pinned: false,
        is_hidden: false,
    })
    .await?;

    let pinned_old_rss = create!(Article {
        title: "Pinned Old RSS",
        slug: "pinned-old-rss",
        link: Some("https://example.com/pinned".to_string()),
        summary: "Pinned",
        source_name: "Test",
        category_id: category.id,
        published_at: days_31_ago,
        is_manual: false,
        is_pinned: true,
        is_hidden: false,
    })
    .await?;

    let manual_old = create!(Article {
        title: "Manual Old",
        slug: "manual-old",
        summary: "Manual editorial",
        source_name: "Redaksi FreeBerita",
        category_id: category.id,
        published_at: days_31_ago,
        is_manual: true,
        is_pinned: false,
        is_hidden: false,
    })
    .await?;

    let hidden_8d = create!(Article {
        title: "Hidden 8d",
        slug: "hidden-8d",
        link: Some("https://example.com/hidden-8d".to_string()),
        summary: "Hidden recent",
        source_name: "Test",
        category_id: category.id,
        published_at: days_8_ago,
        is_manual: false,
        is_pinned: false,
        is_hidden: true,
    })
    .await?;

    let hidden_31d = create!(Article {
        title: "Hidden 31d",
        slug: "hidden-31d",
        link: Some("https://example.com/hidden-31d".to_string()),
        summary: "Hidden very old",
        source_name: "Test",
        category_id: category.id,
        published_at: days_31_ago,
        is_manual: false,
        is_pinned: false,
        is_hidden: true,
    })
    .await?;

    create!(ArticleClick {
        article_id: fresh_rss.id,
        clicked_at: hours_50_ago,
    })
    .await?;
    create!(ArticleClick {
        article_id: fresh_rss.id,
        clicked_at: hours_10_ago,
    })
    .await?;

    let report = rss_sync::cleanup_expired_data().await?;

    assert_eq!(report.articles_deleted, 1);
    assert_eq!(report.hidden_articles_deleted, 1);
    assert_eq!(report.clicks_deleted, 1);

    assert!(expired_rss.fresh().await?.is_none());
    assert!(hidden_31d.fresh().await?.is_none());
    assert!(fresh_rss.fresh().await?.is_some());
    assert!(pinned_old_rss.fresh().await?.is_some());
    assert!(manual_old.fresh().await?.is_some());
    assert!(hidden_8d.fresh().await?.is_some());
    assert_eq!(ArticleClick::query().count().await?, 1);

    Ok(())
}
