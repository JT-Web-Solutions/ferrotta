use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("assets", |table| {
            table.integer("crop_x").nullable();
            table.integer("crop_y").nullable();
            table.integer("crop_width").nullable();
            table.integer("crop_height").nullable();
        })
        .await
}
