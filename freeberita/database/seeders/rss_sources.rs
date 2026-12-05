use std::collections::HashMap;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Category, RssSource};

#[seeder(without_events)]
pub async fn rss_sources() -> laravel::Result<()> {
    super::categories().await?;

    let category_ids: HashMap<String, i64> = Category::all()
        .await?
        .into_iter()
        .map(|category| (category.slug, category.id))
        .collect();

    let defaults = [
        (
            "Antara News Politik",
            "https://www.antaranews.com/rss/politik.xml",
            "nasional-politik",
        ),
        (
            "CNN Indonesia Nasional",
            "https://www.cnnindonesia.com/nasional/rss",
            "nasional-politik",
        ),
        ("Tempo Nasional", "https://rss.tempo.co/nasional", "nasional-politik"),
        (
            "Antara News Ekonomi",
            "https://www.antaranews.com/rss/ekonomi.xml",
            "ekonomi-bisnis",
        ),
        (
            "CNN Indonesia Ekonomi",
            "https://www.cnnindonesia.com/ekonomi/rss",
            "ekonomi-bisnis",
        ),
        (
            "CNBC Indonesia Market",
            "https://www.cnbcindonesia.com/market/rss",
            "ekonomi-bisnis",
        ),
        (
            "Antara News Olahraga",
            "https://www.antaranews.com/rss/olahraga.xml",
            "olahraga",
        ),
        (
            "CNN Indonesia Olahraga",
            "https://www.cnnindonesia.com/olahraga/rss",
            "olahraga",
        ),
        (
            "Antara News Hiburan",
            "https://www.antaranews.com/rss/hiburan.xml",
            "hiburan-drama",
        ),
        (
            "CNN Indonesia Hiburan",
            "https://www.cnnindonesia.com/hiburan/rss",
            "hiburan-drama",
        ),
        (
            "Antara News Tekno",
            "https://www.antaranews.com/rss/tekno.xml",
            "teknologi",
        ),
        (
            "CNN Indonesia Teknologi",
            "https://www.cnnindonesia.com/teknologi/rss",
            "teknologi",
        ),
        (
            "CNBC Indonesia Tech",
            "https://www.cnbcindonesia.com/tech/rss",
            "teknologi",
        ),
        (
            "Antara News Otomotif",
            "https://www.antaranews.com/rss/otomotif.xml",
            "otomotif",
        ),
        (
            "CNN Indonesia Otomotif",
            "https://www.cnnindonesia.com/otomotif/rss",
            "otomotif",
        ),
        (
            "Antara News Lifestyle",
            "https://www.antaranews.com/rss/lifestyle.xml",
            "gaya-hidup",
        ),
        (
            "CNN Indonesia Gaya Hidup",
            "https://www.cnnindonesia.com/gaya-hidup/rss",
            "gaya-hidup",
        ),
    ];

    for (name, rss_url, category_slug) in defaults {
        if let Some(&category_id) = category_ids.get(category_slug) {
            RssSource::first_or_create(
                RssSource::rss_url.eq(rss_url),
                create!(RssSource {
                    name,
                    category_id,
                    is_active: true,
                    ..
                }),
            )
            .await?;
        }
    }

    Ok(())
}
