use app::models::{Team, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn teams_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;
    let team = create!(Team {
        user_id: user.id,
        name: "Test Team",
        personal_team: false,
    })
    .await?;
    let other = User::factory().create().await?;
    team.users().attach(&other).await?;

    app.delete(format!("/teams/{}", team.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    assert!(Team::find(team.id).await?.is_none());
    assert_eq!(team.users().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn personal_teams_cant_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;
    let team = user.personal_team().await?.expect("the user has a team");

    app.delete(format!("/teams/{}", team.id))
        .acting_as(&user)
        .from(&format!("/teams/{}", team.id))
        .await
        .assert_invalid(&["team"]);

    assert!(Team::find(team.id).await?.is_some());

    Ok(())
}
