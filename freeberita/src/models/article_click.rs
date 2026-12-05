use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Article;

#[model(table = "article_clicks")]
pub struct ArticleClick {
    pub id: i64,
    pub article_id: i64,
    #[default]
    pub clicked_at: Timestamp,

    #[belongs_to]
    pub article: BelongsTo<Article>,
}
