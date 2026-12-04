use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("entry_revisions", |table| {
            table.id();
            table.big_integer("entry_id").index();
            // Who did it. The name stays readable after the user is gone.
            table.big_integer("user_id").nullable();
            table.string("user_name");
            table.string("event");
            table.text("note").nullable();
            table.string("title");
            table.string("slug");
            table.string("template").nullable();
            table.json("data");
            table.timestamps();
        })
        .await
}
