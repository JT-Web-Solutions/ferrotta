use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entries", |table| {
            table.timestamp("publish_at").nullable();
        })
        .await
}
