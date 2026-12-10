use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("assets", |table| {
            table.integer("version").default(0);
        })
        .await
}
