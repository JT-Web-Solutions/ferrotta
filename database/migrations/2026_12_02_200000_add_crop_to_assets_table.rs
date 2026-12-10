use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("assets", |table| {
            table.integer("crop_x").nullable();
            table.integer("crop_y").nullable();
            table.integer("crop_width").nullable();
            table.integer("crop_height").nullable();
        })
        .await
}
