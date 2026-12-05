use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "blacklisted_keywords")]
pub struct BlacklistedKeyword {
    pub id: i64,
    pub keyword: String,
    #[default]
    pub created_at: Timestamp,
}
