use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::Article;

pub async fn store(article: Article) -> laravel::Result<Redirect> {
    if article.is_hidden {
        return Ok(Redirect::back().with(
            "error",
            "Artikel yang sedang di-Hide tidak dapat di-Pin sebagai Hero. Unhide terlebih dahulu.",
        ));
    }

    let target_id = article.id;
    db::transaction(async move |_| {
        update!(Article::query().filter(Article::is_pinned.eq(true)) {
            is_pinned: false,
        })
        .await?;

        update!(Article::query().filter(Article::id.eq(target_id)) {
            is_pinned: true,
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::back().with("status", "Artikel berhasil di-Pin sebagai Headline Hero."))
}

pub async fn destroy(mut article: Article) -> laravel::Result<Redirect> {
    update!(article { is_pinned: false }).await?;

    Ok(Redirect::back().with("status", "Pin Headline berhasil dilepas."))
}
