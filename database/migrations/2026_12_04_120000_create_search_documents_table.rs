use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("search_documents", |table| {
            table.id();
            table.big_integer("entry_id").unique();
            table.string("site").index();
            table.string("collection");
            table.string("title");
            table.long_text("body");
            // Title and body in lowercase, which the search in the database compares with.
            table.long_text("words");
            table.timestamp("publish_at").nullable();
            table.timestamps();
        })
        .await
}
