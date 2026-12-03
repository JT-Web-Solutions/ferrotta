use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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
