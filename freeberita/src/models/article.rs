use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Admin, ArticleClick, Category};

#[model]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub link: Option<String>,
    pub summary: String,
    pub content: Option<String>,
    pub thumbnail: Option<String>,
    pub source_name: String,
    pub author_name: Option<String>,
    pub category_id: i64,
    pub admin_id: Option<i64>,
    pub published_at: Timestamp,
    #[default]
    pub is_manual: bool,
    #[default]
    pub is_pinned: bool,
    #[default]
    pub is_hidden: bool,
    #[default]
    pub click_count: i64,
    #[default]
    pub created_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to]
    pub admin: BelongsTo<Option<Admin>>,
    #[has_many]
    pub clicks: HasMany<ArticleClick>,
}
