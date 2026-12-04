use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entries", |table| {
            // Changes to a published entry that aren't live yet.
            table.json("working").nullable();
            // The approval the entry waits for.
            table.json("review").nullable();
        })
        .await
}
