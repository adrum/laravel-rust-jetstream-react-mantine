use app::models::{Team, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn team_names_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;
    let team = user.personal_team().await?.expect("the user has a team");

    app.put(format!("/teams/{}", team.id))
        .acting_as(&user)
        .form([("name", "Test Team")])
        .await
        .assert_redirect();

    let team = Team::find_or_fail(team.id).await?;
    assert_eq!(team.name, "Test Team");

    Ok(())
}

#[laravel::test]
async fn only_the_owner_can_update_the_team_name(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let member = User::factory().create().await?;
    team.users().attach(&member).await?;

    app.put(format!("/teams/{}", team.id))
        .acting_as(&member)
        .form([("name", "Test Team")])
        .await
        .assert_status(403);

    Ok(())
}
