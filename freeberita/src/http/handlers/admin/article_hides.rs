use laravel::model::update;
use laravel::prelude::*;

use crate::models::Article;

pub async fn store(mut article: Article) -> laravel::Result<Redirect> {
    update!(article {
        is_hidden: true,
        is_pinned: false,
    })
    .await?;

    Ok(Redirect::back().with("status", "Artikel berhasil disembunyikan dari halaman publik."))
}

pub async fn destroy(mut article: Article) -> laravel::Result<Redirect> {
    update!(article { is_hidden: false }).await?;

    Ok(Redirect::back().with("status", "Artikel kembali ditampilkan di halaman publik."))
}
