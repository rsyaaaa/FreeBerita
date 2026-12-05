use laravel::db::seeder;
use laravel::model::create;

use crate::models::Admin;

#[seeder(without_events)]
pub async fn admins() -> laravel::Result<()> {
    for (username, display_name) in [("rasya", "Rasya"), ("rasky", "Rasky")] {
        Admin::first_or_create(
            Admin::username.eq(username),
            create!(Admin {
                display_name,
                password: "12345",
                ..
            }),
        )
        .await?;
    }

    Ok(())
}
