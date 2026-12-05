mod admins;
mod categories;
mod rss_sources;

pub use admins::admins;
pub use categories::categories;
pub use rss_sources::rss_sources;

use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    admins().await?;
    categories().await?;
    rss_sources().await?;

    Ok(())
}
