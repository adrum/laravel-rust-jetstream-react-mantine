use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_leave_teams(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let member = User::factory().with_personal_team().create().await?;
    team.users().attach(&member).await?;

    app.delete(format!("/teams/{}/members/{}", team.id, member.id))
        .acting_as(&member)
        .await
        .assert_redirect_to("/dashboard");

    assert_eq!(team.users().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn team_owners_cant_leave_their_own_team(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");

    app.delete(format!("/teams/{}/members/{}", team.id, owner.id))
        .acting_as(&owner)
        .from(&format!("/teams/{}", team.id))
        .await
        .assert_invalid(&["team"]);

    Ok(())
}
