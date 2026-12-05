use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rss_sources", |table| {
            table.id();
            table.string("name");
            table.string("rss_url").unique();
            table
                .foreign_id("category_id")
                .references("categories")
                .restrict_on_delete();
            table.boolean("is_active").default(true);
            table.timestamp("last_synced_at").nullable();
            table.string("last_status").nullable();
            table.text("last_error").nullable();
            table.timestamp("created_at").use_current();

            table.index(["category_id", "is_active"]);
        })
        .await
}
