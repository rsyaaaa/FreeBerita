use laravel::db::seeder;
use laravel::model::create;

use crate::models::Category;

#[seeder(without_events)]
pub async fn categories() -> laravel::Result<()> {
    let defaults = [
        ("Nasional & Politik", "nasional-politik", 1),
        ("Ekonomi & Bisnis", "ekonomi-bisnis", 2),
        ("Olahraga", "olahraga", 3),
        ("Hiburan & Drama", "hiburan-drama", 4),
        ("Teknologi", "teknologi", 5),
        ("Otomotif", "otomotif", 6),
        ("Gaya Hidup", "gaya-hidup", 7),
    ];

    for (name, slug, sort_order) in defaults {
        Category::first_or_create(Category::slug.eq(slug), create!(Category { name, sort_order, .. })).await?;
    }

    Ok(())
}
