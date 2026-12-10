use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entries", |table| {
            table.string("template").nullable();
        })
        .await
}
