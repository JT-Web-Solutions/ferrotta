use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entries", |table| {
            table.timestamp("publish_at").nullable();
        })
        .await
}
