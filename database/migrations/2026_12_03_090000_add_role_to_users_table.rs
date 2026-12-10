use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Everyone who could sign in before roles existed could do everything, and keeps doing so.
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("admin");
        })
        .await
}
