use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Article;

#[model]
#[derive(Authenticatable)]
pub struct Admin {
    pub id: i64,
    #[auth(username)]
    pub username: String,
    pub display_name: Option<String>,
    #[column("password_hash")]
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub last_login_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub articles: HasMany<Article>,
}
