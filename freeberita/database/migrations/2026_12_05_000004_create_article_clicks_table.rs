use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("article_clicks", |table| {
            table.id();
            table
                .foreign_id("article_id")
                .references("articles")
                .cascade_on_delete();
            table.timestamp("clicked_at").use_current();

            table.index(["article_id", "clicked_at"]);
            table.index(["clicked_at"]);
        })
        .await
}
