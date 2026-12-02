use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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
