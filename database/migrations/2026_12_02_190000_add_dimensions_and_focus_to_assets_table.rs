use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("assets", |table| {
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.integer("focus_x").nullable();
            table.integer("focus_y").nullable();
        })
        .await
}
