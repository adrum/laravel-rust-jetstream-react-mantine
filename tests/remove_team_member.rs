use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn team_members_can_be_removed_from_teams(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let member = User::factory().create().await?;
    team.users().attach(&member).await?;

    app.delete(format!("/teams/{}/members/{}", team.id, member.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    assert_eq!(team.users().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn only_the_team_owner_can_remove_team_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let member = User::factory().create().await?;
    let other = User::factory().create().await?;
    team.users().attach([&member, &other]).await?;

    app.delete(format!("/teams/{}/members/{}", team.id, member.id))
        .acting_as(&other)
        .await
        .assert_status(403);

    assert_eq!(team.users().count().await?, 2);

    Ok(())
}
