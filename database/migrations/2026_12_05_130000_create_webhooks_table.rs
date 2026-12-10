use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhooks", |table| {
            table.id();
            table.string("url");
            table.text("secret");
            // What the address answered last. Nothing while it wasn't reached.
            table.integer("last_status").nullable();
            table.timestamp("last_sent_at").nullable();
            table.timestamps();
        })
        .await
}
