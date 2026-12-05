use laravel::console::{Console, command};

use crate::services::rss_sync;

/// Tarik dan normalisasi seluruh sumber RSS aktif secara paralel.
#[command("rss:sync")]
pub async fn sync(console: &mut Console) -> laravel::Result<()> {
    console.info("Memulai sinkronisasi RSS...");

    let report = rss_sync::sync_all_sources().await?;

    console.success(format!(
        "Sinkronisasi selesai: {} sumber dicek ({} sukses, {} gagal), {} artikel masuk, {} dilewati.",
        report.sources_checked,
        report.sources_succeeded,
        report.sources_failed,
        report.articles_inserted,
        report.articles_skipped,
    ));

    Ok(())
}

/// Bersihkan artikel RSS kedaluwarsa dan log klik lama dari SQLite.
#[command("rss:cleanup")]
pub async fn cleanup(console: &mut Console) -> laravel::Result<()> {
    let report = rss_sync::cleanup_expired_data().await?;

    console.success(format!(
        "Pembersihan selesai: {} artikel RSS (>7h) dihapus, {} artikel tersembunyi (>30h) dihapus, {} log klik (>48j) dihapus.",
        report.articles_deleted,
        report.hidden_articles_deleted,
        report.clicks_deleted,
    ));

    Ok(())
}
