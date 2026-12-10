use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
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
