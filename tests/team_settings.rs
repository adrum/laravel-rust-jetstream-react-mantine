use app::models::User;
use laravel::model::joined;
use laravel::testing::prelude::*;

use app::models::Membership;

#[laravel::test]
async fn the_team_settings_page_shows_the_team(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;
    let team = user.personal_team().await?.expect("the user has a team");
    let member = User::factory().create().await?;
    team.users()
        .attach((
            &member,
            joined!(Membership {
                role: Some("admin".to_owned())
            }),
        ))
        .await?;

    app.get(format!("/teams/{}", team.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Teams/Show")
        .equals("team.name", team.name.as_str())
        .equals("team.owner.id", user.id)
        .has_count("team.users", 1)
        .equals("team.users.0.membership.role", "admin")
        .has_count("team.team_invitations", 0)
        .has_count("availableRoles", 2)
        .equals("availableRoles.0.key", "admin")
        .equals("permissions.canDeleteTeam", true)
        .equals("permissions.canAddTeamMembers", true);

    Ok(())
}

#[laravel::test]
async fn members_see_the_team_without_owner_permissions(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let member = User::factory().create().await?;
    team.users()
        .attach((
            &member,
            joined!(Membership {
                role: Some("editor".to_owned())
            }),
        ))
        .await?;

    app.get(format!("/teams/{}", team.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("permissions.canDeleteTeam", false)
        .equals("permissions.canAddTeamMembers", false);

    Ok(())
}

#[laravel::test]
async fn outsiders_cannot_see_a_team(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let outsider = User::factory().with_personal_team().create().await?;

    app.get(format!("/teams/{}", team.id))
        .acting_as(&outsider)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn users_can_switch_to_a_team_they_belong_to(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let member = User::factory().with_personal_team().create().await?;
    team.users().attach(&member).await?;

    app.put("/current-team")
        .acting_as(&member)
        .form([("team_id", team.id.to_string())])
        .await
        .assert_redirect_to("/dashboard");

    let member = User::find(member.id).await?.expect("the member exists");
    assert_eq!(member.current_team_id, Some(team.id));

    let outsider = User::factory().with_personal_team().create().await?;

    app.put("/current-team")
        .acting_as(&outsider)
        .form([("team_id", team.id.to_string())])
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn pages_share_the_current_team_and_all_teams(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;
    let team = user.personal_team().await?.expect("the user has a team");

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.current_team.id", team.id)
        .has_count("auth.user.all_teams", 1);

    let user = User::find(user.id).await?.expect("the user exists");
    assert_eq!(user.current_team_id, Some(team.id));

    Ok(())
}
