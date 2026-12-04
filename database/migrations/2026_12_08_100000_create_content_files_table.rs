use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("content_files", |table| {
            table.id();
            // The file's place in the content folder, such as `collections/pages.yaml`.
            table.string("path").unique();
            // Empty for a file that was deleted, so that importing the folder doesn't bring it back.
            table.long_text("body").nullable();
            table.timestamps();
        })
        .await
}
