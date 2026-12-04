use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entries", |table| {
            // The page an entry is below, in a collection that arranges its entries as a tree.
            table.big_integer("parent_id").nullable();
            table.integer("position").default(0);
            // The slugs from the top of the tree down to the entry, such as `services/design`.
            table.string("path").nullable();
        })
        .await
}
