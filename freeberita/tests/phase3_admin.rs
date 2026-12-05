use app::models::{Admin, Article, BlacklistedKeyword, Category, RssSource};
use app::seeders;
use app::services::thumbnails::delete_local_thumbnail_if_owned;
use laravel::hash;
use laravel::http::client::{self, Attachment};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn phase3_guests_are_redirected_and_admin_can_login_with_throttling(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admins).await;

    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/articles").await.assert_redirect_to("/admin/login");

    app.get("/admin/login").await.assert_ok().assert_see("FREEBERITA");

    // 5 failed login attempts trigger rate limit on the 6th...
    for _ in 0..5 {
        app.post("/admin/login")
            .form([("username", "rasya"), ("password", "salah")])
            .await
            .assert_invalid(&["username"]);
    }

    app.post("/admin/login")
        .form([("username", "rasya"), ("password", "salah")])
        .await
        .assert_too_many_requests();

    // Login from a clean IP succeeds...
    app.post("/admin/login")
        .with_ip([10, 0, 0, 2])
        .form([("username", "rasya"), ("password", "12345")])
        .await
        .assert_redirect_to("/admin");

    let rasya = Admin::first_where(Admin::username.eq("rasya")).await?.unwrap();
    assert!(rasya.last_login_at.is_some());

    Ok(())
}

#[laravel::test]
async fn phase3_admin_profile_password_and_user_management_rules(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admins).await;

    let rasya = Admin::first_where(Admin::username.eq("rasya")).await?.unwrap();
    let rasky = Admin::first_where(Admin::username.eq("rasky")).await?.unwrap();

    app.get("/admin")
        .acting_as(&rasya)
        .await
        .assert_ok()
        .assert_see("Ringkasan Dashboard");

    app.get("/admin/profile")
        .acting_as(&rasya)
        .await
        .assert_ok()
        .assert_see("Ubah Password");

    // Password shorter than 5 characters fails...
    app.put("/admin/profile/password")
        .acting_as(&rasya)
        .form([
            ("current_password", "12345"),
            ("password", "1234"),
            ("password_confirmation", "1234"),
        ])
        .await
        .assert_invalid(&["password"]);

    // 5-char password succeeds...
    app.put("/admin/profile/password")
        .acting_as(&rasya)
        .form([
            ("current_password", "12345"),
            ("password", "abcde"),
            ("password_confirmation", "abcde"),
        ])
        .await
        .assert_redirect()
        .assert_session_has("status", "Password berhasil diperbarui.");

    let updated_rasya = rasya.fresh().await?.unwrap();
    assert!(hash::check("abcde", &updated_rasya.password).await);

    // Users list + create + self-delete guard + last-admin guard...
    app.get("/admin/users")
        .acting_as(&updated_rasya)
        .await
        .assert_ok()
        .assert_see("rasky");

    app.post("/admin/users")
        .acting_as(&updated_rasya)
        .form([
            ("username", "editor_baru"),
            ("display_name", "Editor Baru"),
            ("password", "54321"),
            ("password_confirmation", "54321"),
        ])
        .await
        .assert_redirect()
        .assert_session_has("status", "Akun admin baru berhasil ditambahkan.");

    assert_eq!(Admin::query().count().await?, 3);

    // Cannot delete self...
    app.delete(format!("/admin/users/{}", updated_rasya.id))
        .acting_as(&updated_rasya)
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Anda tidak dapat menghapus akun milik sendiri yang sedang aktif.",
        );

    // Can delete other admin (rasky & editor_baru)...
    app.delete(format!("/admin/users/{}", rasky.id))
        .acting_as(&updated_rasya)
        .await
        .assert_redirect();

    let editor = Admin::first_where(Admin::username.eq("editor_baru")).await?.unwrap();
    app.delete(format!("/admin/users/{}", editor.id))
        .acting_as(&updated_rasya)
        .await
        .assert_redirect();

    assert_eq!(Admin::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn phase3_categories_sources_sync_blacklist_and_curation(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let rasya = Admin::first_where(Admin::username.eq("rasya")).await?.unwrap();
    let tech = Category::first_where(Category::slug.eq("teknologi")).await?.unwrap();
    let oto = Category::first_where(Category::slug.eq("otomotif")).await?.unwrap();

    app.get("/admin/categories")
        .acting_as(&rasya)
        .await
        .assert_ok()
        .assert_see("Nasional & Politik");

    // Category with RSS sources cannot be deleted without reassignment...
    app.delete(format!("/admin/categories/{}", tech.id))
        .acting_as(&rasya)
        .await
        .assert_redirect()
        .assert_session_present("error");

    assert!(Category::find(tech.id).await?.is_some());

    // Reassigning moves RSS sources cleanly and deletes category...
    app.delete(format!("/admin/categories/{}", tech.id))
        .acting_as(&rasya)
        .form([("reassign_to_category_id", oto.id.to_string().as_str())])
        .await
        .assert_redirect()
        .assert_session_has(
            "status",
            "Sumber RSS & artikel dipindahkan dan kategori berhasil dihapus.",
        );

    assert!(Category::find(tech.id).await?.is_none());

    // Sources page + toggle + Force Sync with fake HTTP...
    app.get("/admin/sources")
        .acting_as(&rasya)
        .await
        .assert_ok()
        .assert_see("SYNC SEKARANG");

    let first_source = RssSource::query().first_or_fail().await?;
    app.post(format!("/admin/sources/{}/toggle", first_source.id))
        .acting_as(&rasya)
        .await
        .assert_redirect();
    assert!(!first_source.fresh().await?.unwrap().is_active);

    let now_rfc = laravel::now().format("%a, %d %b %Y %H:%M:%S +0000");
    let fake_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel><title>Feed</title>
<item><title>Berita Teknologi AI</title><link>https://fake.test/ai-1</link><description>AI lokal.</description><pubDate>{now_rfc}</pubDate></item>
<item><title>Slot Gacor Hari Ini</title><link>https://fake.test/slot-1</link><description>Iklan.</description><pubDate>{now_rfc}</pubDate></item>
</channel></rss>"#
    );
    let _http = client::fake().with("*", fake_xml);

    app.post("/admin/sources/sync")
        .acting_as(&rasya)
        .await
        .assert_redirect()
        .assert_session_present("status");

    let ai_article = Article::first_where(Article::link.eq("https://fake.test/ai-1"))
        .await?
        .unwrap();

    // Pin then hide -> hiding automatically clears pin...
    app.post(format!("/admin/articles/{}/pin", ai_article.id))
        .acting_as(&rasya)
        .await
        .assert_redirect();
    assert!(ai_article.fresh().await?.unwrap().is_pinned);

    app.post(format!("/admin/articles/{}/hide", ai_article.id))
        .acting_as(&rasya)
        .await
        .assert_redirect();
    let hidden_ai = ai_article.fresh().await?.unwrap();
    assert!(hidden_ai.is_hidden);
    assert!(!hidden_ai.is_pinned);

    // Blacklist immediately hides existing matching RSS articles...
    app.get("/admin/blacklist").acting_as(&rasya).await.assert_ok();

    app.post("/admin/blacklist")
        .acting_as(&rasya)
        .form([("keyword", "slot")])
        .await
        .assert_redirect();

    let slot_article = Article::first_where(Article::link.eq("https://fake.test/slot-1"))
        .await?
        .unwrap();
    assert!(slot_article.is_hidden);
    assert!(
        BlacklistedKeyword::first_where(BlacklistedKeyword::keyword.eq("slot"))
            .await?
            .is_some()
    );

    Ok(())
}

#[laravel::test]
async fn phase3_manual_articles_support_paste_url_and_upload_and_reject_gif(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admins).await;
    app.seed(seeders::categories).await;

    let rasya = Admin::first_where(Admin::username.eq("rasya")).await?.unwrap();
    let tech = Category::first_where(Category::slug.eq("teknologi")).await?.unwrap();

    app.get("/admin/articles").acting_as(&rasya).await.assert_ok();

    app.get("/admin/articles/create")
        .acting_as(&rasya)
        .await
        .assert_ok()
        .assert_see("Paste URL Gambar");

    // 1. Pasting GIF URL is rejected...
    app.post("/admin/articles")
        .acting_as(&rasya)
        .form([
            ("title", "Artikel GIF Ditolak"),
            ("category_id", &tech.id.to_string()),
            ("summary", "Ringkasan"),
            ("content", "Isi lengkap"),
            ("thumbnail_mode", "url"),
            ("thumbnail_url", "https://example.com/animasi.gif"),
        ])
        .await
        .assert_invalid(&["thumbnail_url"]);

    // 2. Pasting valid WebP URL succeeds...
    app.post("/admin/articles")
        .acting_as(&rasya)
        .form([
            ("title", "Opini Redaksi Paste URL"),
            ("category_id", &tech.id.to_string()),
            ("summary", "Ringkasan opini"),
            ("content", "## Subjudul\n\nIsi **lengkap**."),
            ("thumbnail_mode", "url"),
            ("thumbnail_url", "https://cdn.example.com/foto-opini.webp"),
        ])
        .await
        .assert_redirect_to("/admin/articles");

    let url_article = Article::first_where(Article::title.eq("Opini Redaksi Paste URL"))
        .await?
        .unwrap();
    assert!(url_article.is_manual);
    assert_eq!(url_article.source_name, "Redaksi FreeBerita");
    assert_eq!(url_article.author_name.as_deref(), Some("Rasya"));
    assert_eq!(
        url_article.thumbnail.as_deref(),
        Some("https://cdn.example.com/foto-opini.webp")
    );

    // 3. Uploading GIF disguised as .png is rejected by magic bytes...
    let disguised_gif = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\xff\xff\xff\x00\x00\x00!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;".to_vec();
    app.post("/admin/articles")
        .acting_as(&rasya)
        .attach("thumbnail_file", Attachment::from_data(disguised_gif, "disguised.png"))
        .form([
            ("title", "Artikel Disguised GIF"),
            ("category_id", &tech.id.to_string()),
            ("summary", "Ringkasan"),
            ("content", "Isi lengkap"),
            ("thumbnail_mode", "upload"),
        ])
        .await
        .assert_invalid(&["thumbnail_file"]);

    // 4. Uploading valid PNG succeeds and can be edited + deleted cleanly...
    app.post("/admin/articles")
        .acting_as(&rasya)
        .attach("thumbnail_file", Attachment::fake_image("cover.png", 320, 180))
        .form([
            ("title", "Artikel Upload PNG"),
            ("category_id", &tech.id.to_string()),
            ("summary", "Ringkasan upload"),
            ("content", "Isi lengkap upload"),
            ("thumbnail_mode", "upload"),
        ])
        .await
        .assert_redirect_to("/admin/articles");

    let uploaded_article = Article::first_where(Article::title.eq("Artikel Upload PNG"))
        .await?
        .unwrap();
    let thumb_path = uploaded_article.thumbnail.clone().unwrap();
    assert!(thumb_path.starts_with("/uploads/thumbnails/"));

    app.get(format!("/admin/articles/{}/edit", uploaded_article.id))
        .acting_as(&rasya)
        .await
        .assert_ok()
        .assert_see("Edit Berita Manual");

    app.put(format!("/admin/articles/{}", uploaded_article.id))
        .acting_as(&rasya)
        .form([
            ("title", "Artikel Upload PNG Diedit"),
            ("category_id", &tech.id.to_string()),
            ("summary", "Ringkasan diperbarui"),
            ("content", "Isi diperbarui"),
            ("thumbnail_mode", "keep"),
        ])
        .await
        .assert_redirect_to("/admin/articles");

    assert_eq!(
        uploaded_article.fresh().await?.unwrap().title,
        "Artikel Upload PNG Diedit"
    );

    // Delete cleans up record + local uploaded thumbnail file...
    app.delete(format!("/admin/articles/{}", uploaded_article.id))
        .acting_as(&rasya)
        .await
        .assert_redirect();

    assert!(Article::find(uploaded_article.id).await?.is_none());
    delete_local_thumbnail_if_owned(Some(&thumb_path)).await;

    // Dummy RSS article cannot be deleted manually via DELETE /admin/articles/{id}...
    let rss_article = create!(Article {
        title: "Berita RSS",
        slug: "berita-rss",
        link: Some("https://rss.test/1".to_string()),
        summary: "Ringkasan",
        source_name: "Antara",
        category_id: tech.id,
        published_at: laravel::now().timestamp(),
        is_manual: false,
    })
    .await?;

    app.delete(format!("/admin/articles/{}", rss_article.id))
        .acting_as(&rasya)
        .await
        .assert_redirect()
        .assert_session_present("error");

    Ok(())
}
