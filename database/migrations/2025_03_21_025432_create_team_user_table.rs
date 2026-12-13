use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("team_user", |table| {
            table.id();
            table.foreign_id("team_id");
            table.foreign_id("user_id");
            table.string("role").nullable();
            table.timestamps();

            table.unique(["team_id", "user_id"]);
        })
        .await
}
