use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activities", |table| {
            table.id();
            // Kept without a foreign key, so the log outlives the user it names.
            table.big_integer("user_id").nullable();
            table.string("user_name");
            table.string("impersonator").nullable();
            table.string("action");
            table.string("kind");
            table.text("subject");
            table.string("detail").nullable();
            table.string("site").nullable();
            table.timestamps();

            table.index("created_at");
        })
        .await
}
