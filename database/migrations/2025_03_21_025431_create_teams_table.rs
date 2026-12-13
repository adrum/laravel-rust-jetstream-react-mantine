use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            table.foreign_id("user_id").index();
            table.string("name");
            table.boolean("personal_team");
            table.timestamps();
        })
        .await
}
