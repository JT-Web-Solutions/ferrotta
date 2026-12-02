use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("assets", |table| {
            table.id();
            table.string("path").unique();
            table.string("name");
            table.string("mime");
            table.big_integer("size");
            table.text("alt").nullable();
            table.timestamps();
        })
        .await
}
