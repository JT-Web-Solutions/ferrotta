use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("redirections", |table| {
            table.id();
            table.string("site");
            // The address inside the website that's redirected, such as `/old` or `/old/*`.
            table.string("source");
            table.text("target");
            table.integer("status");
            // Whether ferrotta made the redirect itself, when an entry's address changed.
            table.boolean("automatic").default(false);
            table.big_integer("hits").default(0);
            table.timestamp("last_hit_at").nullable();
            table.timestamps();

            table.unique(["site", "source"]);
        })
        .await
}
