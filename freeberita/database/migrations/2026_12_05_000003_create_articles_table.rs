use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.string("title");
            table.string("slug");
            table.string("link").nullable().unique();
            table.text("summary");
            table.long_text("content").nullable();
            table.text("thumbnail").nullable();
            table.string("source_name");
            table.string("author_name").nullable();
            table
                .foreign_id("category_id")
                .references("categories")
                .restrict_on_delete();
            table
                .foreign_id("admin_id")
                .nullable()
                .references("admins")
                .null_on_delete();
            table.timestamp("published_at");
            table.boolean("is_manual").default(false);
            table.boolean("is_pinned").default(false);
            table.boolean("is_hidden").default(false);
            table.big_integer("click_count").default(0);
            table.timestamp("created_at").use_current();

            table.index(["is_hidden", "published_at"]);
            table.index(["category_id", "is_hidden", "published_at"]);
            table.index(["is_pinned"]);
            table.index(["is_manual"]);
        })
        .await
}
