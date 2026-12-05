use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Category;

#[model(table = "rss_sources")]
pub struct RssSource {
    pub id: i64,
    pub name: String,
    pub rss_url: String,
    pub category_id: i64,
    #[default]
    pub is_active: bool,
    pub last_synced_at: Option<Timestamp>,
    pub last_status: Option<String>,
    pub last_error: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
}
