use app::models::{Membership, User};
use laravel::model::joined;
use laravel::testing::prelude::*;

#[laravel::test]
async fn team_member_roles_can_be_updated(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let member = User::factory().create().await?;
    team.users()
        .attach((
            &member,
            joined!(Membership {
                role: Some("admin".to_owned())
            }),
        ))
        .await?;

    app.put(format!("/teams/{}/members/{}", team.id, member.id))
        .acting_as(&owner)
        .form([("role", "editor")])
        .await
        .assert_redirect();

    let role = member.team_role(&team).await?.expect("the member has a role");
    assert_eq!(role.key, "editor");
    assert!(member.has_team_permission(&team, "create").await?);
    assert!(!member.has_team_permission(&team, "delete").await?);

    Ok(())
}

#[laravel::test]
async fn only_the_team_owner_can_update_team_member_roles(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let member = User::factory().create().await?;
    team.users()
        .attach((
            &member,
            joined!(Membership {
                role: Some("admin".to_owned())
            }),
        ))
        .await?;

    app.put(format!("/teams/{}/members/{}", team.id, member.id))
        .acting_as(&member)
        .form([("role", "editor")])
        .await
        .assert_status(403);

    let role = member.team_role(&team).await?.expect("the member has a role");
    assert_eq!(role.key, "admin");

    Ok(())
}
