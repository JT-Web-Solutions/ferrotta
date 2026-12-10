use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("form_submissions", |table| {
            table.id();
            table.string("form").index();
            table.string("site");
            table.json("data");
            table.timestamps();
        })
        .await
}
