use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("team_invitations", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.string("email");
            table.string("role").nullable();
            table.timestamps();

            table.unique(["team_id", "email"]);
        })
        .await
}
