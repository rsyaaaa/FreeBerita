use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blacklisted_keywords", |table| {
            table.id();
            table.string("keyword").unique();
            table.timestamp("created_at").use_current();
        })
        .await
}
