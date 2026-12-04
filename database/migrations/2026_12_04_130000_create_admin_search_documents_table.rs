use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("admin_search_documents", |table| {
            table.id();
            table.string("kind");
            table.big_integer("record_id");
            table.string("site");
            table.string("scope");
            table.string("title");
            table.long_text("body");
            // Title and body in lowercase, which the search in the database compares with.
            table.long_text("words");
            table.timestamps();
            table.unique(["kind", "record_id"]);
        })
        .await
}
