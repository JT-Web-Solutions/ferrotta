use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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
