use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::Admin;

#[derive(Serialize)]
struct AdminRow {
    id: i64,
    username: String,
    display_name: String,
    created_at: String,
    last_login_at: String,
    is_self: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAdmin {
    #[transform(lowercase)]
    #[validate(required, alpha_dash, ascii, min_length(3), max_length(64), unique(Admin::username))]
    pub username: String,
    #[validate(max_length(100))]
    pub display_name: Option<String>,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn index(Authenticated(current): Authenticated<Admin>) -> laravel::Result<View> {
    let total_admins = Admin::query().count().await?;
    let admins: Vec<AdminRow> = Admin::query()
        .order_by(Admin::created_at)
        .order_by(Admin::id)
        .get()
        .await?
        .into_iter()
        .map(|admin| {
            let created_at = admin
                .created_at
                .in_tz("Asia/Jakarta")
                .map(|z| z.format("%d %b %Y"))
                .unwrap_or_else(|_| admin.created_at.format("%d %b %Y"));
            let last_login_at = admin
                .last_login_at
                .map(|ts| {
                    ts.in_tz("Asia/Jakarta")
                        .map(|z| z.format("%d %b %Y %H:%M WIB"))
                        .unwrap_or_else(|_| ts.format("%d %b %Y %H:%M UTC"))
                })
                .unwrap_or_else(|| "Belum Pernah".to_string());

            AdminRow {
                id: admin.id,
                username: admin.username,
                display_name: admin.display_name.unwrap_or_else(|| "-".to_string()),
                created_at,
                last_login_at,
                is_self: admin.id == current.id,
            }
        })
        .collect();

    Ok(view("admin.users", data! { admins, total_admins }))
}

pub async fn store(Valid(input): Valid<StoreAdmin>) -> laravel::Result<Redirect> {
    create!(Admin {
        username: &input.username,
        display_name: input.display_name,
        password: &input.password,
    })
    .await?;

    Ok(Redirect::back().with("status", "Akun admin baru berhasil ditambahkan."))
}

pub async fn destroy(Authenticated(current): Authenticated<Admin>, target: Admin) -> laravel::Result<Redirect> {
    if target.id == current.id {
        return Ok(Redirect::back().with(
            "error",
            "Anda tidak dapat menghapus akun milik sendiri yang sedang aktif.",
        ));
    }

    let total_admins = Admin::query().count().await?;
    if total_admins <= 1 {
        return Ok(Redirect::back().with(
            "error",
            "Penghapusan ditolak: sistem wajib menyisakan minimal 1 akun admin.",
        ));
    }

    target.delete().await?;

    Ok(Redirect::back().with("status", "Akun admin berhasil dihapus."))
}
