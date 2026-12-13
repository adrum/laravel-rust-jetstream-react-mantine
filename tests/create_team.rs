use app::models::{Team, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_create_team_page_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;

    app.get("/teams/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Teams/Create");

    Ok(())
}

#[laravel::test]
async fn teams_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;

    app.post("/teams")
        .acting_as(&user)
        .form([("name", "Test Team")])
        .await
        .assert_redirect_to("/dashboard");

    let teams = user.owned_teams().get().await?;
    assert_eq!(teams.len(), 2);

    let team = Team::first_where(Team::name.eq("Test Team"))
        .await?
        .expect("the team was created");
    assert!(!team.personal_team);

    let user = User::find(user.id).await?.expect("the user exists");
    assert_eq!(user.current_team_id, Some(team.id));

    Ok(())
}

#[laravel::test]
async fn team_names_are_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;

    app.post("/teams")
        .acting_as(&user)
        .from("/teams/create")
        .form([("name", "")])
        .await
        .assert_invalid_in("createTeam", &["name"]);

    Ok(())
}
