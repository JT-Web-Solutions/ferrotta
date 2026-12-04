use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("terms", |table| {
            table.id();
            table.string("taxonomy");
            table.string("slug");
            table.string("title");
            // What the term is called on other websites than the default one, by the website's handle.
            table.json("titles");
            table.timestamps();

            table.unique(["taxonomy", "slug"]);
        })
        .await
}
