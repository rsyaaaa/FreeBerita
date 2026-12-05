use laravel::prelude::*;

use crate::services::rss_sync;

pub async fn store() -> laravel::Result<Redirect> {
    let report = rss_sync::sync_all_sources().await?;

    let message = format!(
        "Force Sync selesai: {} sumber dicek ({} sukses, {} error), {} berita baru masuk, {} dilewati.",
        report.sources_checked,
        report.sources_succeeded,
        report.sources_failed,
        report.articles_inserted,
        report.articles_skipped
    );

    Ok(Redirect::back().with("status", message))
}
