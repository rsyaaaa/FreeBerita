use laravel::http::{Next, Request, Response, middleware};

use crate::models::Admin;

#[middleware]
pub async fn share_admin(request: Request, next: Next) -> laravel::Result<Response> {
    let admin: Option<Admin> = request.user().await?;
    laravel::view::share("current_admin", admin);
    laravel::view::share("current_path", request.path().to_string());

    Ok(next.run(request).await)
}
