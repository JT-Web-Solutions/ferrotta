use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("entries", |table| {
            table.id();
            table.string("collection");
            table.string("slug");
            table.string("title");
            table.boolean("published").default(false);
            table.json("data");
            table.timestamps();

            table.unique(["collection", "slug"]);
        })
        .await
}
