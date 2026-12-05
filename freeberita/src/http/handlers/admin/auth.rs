use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::view::View;

use crate::http::handlers::admin::dashboard;
use crate::models::Admin;

#[laravel::input]
#[validate(anyone)]
pub struct AdminLogin {
    #[validate(required)]
    pub username: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> View {
    view("admin.login", ())
}

pub async fn store(auth: Auth<Admin>, input: ValidRequest<AdminLogin>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("admin-login:{}|{}", input.username.to_lowercase(), input.request().ip());

    rate_limit::check(&key, limit).await??;

    let mut admin = match auth
        .attempt(&input.username, &input.password)
        .remember(input.remember)
        .await
    {
        Ok(admin) => admin,
        Err(err) => {
            rate_limit::hit(&key, limit).await?;
            return Err(err);
        }
    };

    rate_limit::clear(&key).await?;

    let now = laravel::now().timestamp();
    let _ = update!(admin {
        last_login_at: Some(now),
    })
    .await;

    Ok(Redirect::intended(dashboard::index, ()))
}

pub async fn destroy(auth: Auth<Admin>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(redirect!(create))
}
