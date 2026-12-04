use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("missing_pages", |table| {
            table.id();
            table.string("site");
            // The address inside the website that visitors asked for and that has no page.
            table.string("path");
            table.big_integer("hits").default(0);
            table.timestamp("last_hit_at");
            table.timestamps();

            table.unique(["site", "path"]);
        })
        .await
}
