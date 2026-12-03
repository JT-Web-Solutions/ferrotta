use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Everyone who could sign in before roles existed could do everything, and keeps doing so.
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("admin");
        })
        .await
}
