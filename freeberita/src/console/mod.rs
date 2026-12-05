mod inspire;
mod rss_sync;

use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.use_cache("database");

    schedule
        .call(async || {
            crate::services::rss_sync::sync_all_sources().await?;
            Ok(())
        })
        .name("rss-sync")
        .every_fifteen_minutes()
        .without_overlapping_for(10.minutes());

    schedule
        .call(async || {
            crate::services::rss_sync::cleanup_expired_data().await?;
            Ok(())
        })
        .name("rss-cleanup")
        .daily()
        .without_overlapping_for(30.minutes());
}
