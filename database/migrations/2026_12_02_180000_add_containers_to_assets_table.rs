use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("assets", |table| {
            table.string("container").default("main");
            table.string("folder").default("");
            table.json("tags").default("[]");
            table.drop_unique(["path"]);
            table.unique(["container", "path"]);
            table.index(["container", "folder"]);
        })
        .await?;

    tx.schema()
        .create("asset_folders", |table| {
            table.id();
            table.string("container");
            table.string("path");
            table.timestamps();

            table.unique(["container", "path"]);
        })
        .await
}
