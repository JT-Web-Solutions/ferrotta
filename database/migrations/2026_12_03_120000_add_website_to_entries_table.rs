use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entries", |table| {
            // The handle of the website the entry belongs to.
            table.string("site").default("default");
            // The entry of the default website whose values this one takes over where it has none.
            table.big_integer("origin_id").nullable();

            // Two websites may use the same slug, such as `about` in two languages.
            table.drop_unique(["collection", "slug"]);
            table.unique(["collection", "site", "slug"]);
            table.index("origin_id");
        })
        .await
}
