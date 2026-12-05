use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Article, RssSource};

#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    #[default]
    pub sort_order: i32,
    #[default]
    pub created_at: Timestamp,

    #[has_many]
    pub rss_sources: HasMany<RssSource>,
    #[has_many]
    pub articles: HasMany<Article>,
}
