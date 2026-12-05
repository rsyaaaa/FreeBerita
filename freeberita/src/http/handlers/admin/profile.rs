use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::model::update;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::Admin;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(max_length(100))]
    pub display_name: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn show(Authenticated(admin): Authenticated<Admin>) -> View {
    view("admin.profile", data! { admin })
}

pub async fn update(
    Authenticated(mut admin): Authenticated<Admin>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    update!(admin {
        display_name: input.display_name,
    })
    .await?;

    Ok(Redirect::back().with("status", "Profil admin berhasil diperbarui."))
}

pub async fn update_password(auth: Auth<Admin>, Valid(input): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;

    Ok(Redirect::back().with("status", "Password berhasil diperbarui."))
}
