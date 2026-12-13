use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn user_accounts_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/user")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_guest();

    assert!(User::find(user.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_correct_password_must_be_provided_before_an_account_can_be_deleted(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/user")
        .acting_as(&user)
        .from("/user/profile")
        .form([("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    assert!(User::find(user.id).await?.is_some());

    Ok(())
}

// @chisel-teams
#[laravel::test]
async fn deleting_an_account_deletes_the_teams_it_owns(app: Application) -> laravel::Result<()> {
    use app::models::Team;

    let user = create!(User::factory().with_personal_team() { password: "password" }).await?;
    let other = User::factory().with_personal_team().create().await?;
    let other_team = other.personal_team().await?.expect("the other user has a team");
    other_team.users().attach(&user).await?;

    app.delete("/user")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_guest();

    assert!(!Team::query().filter(Team::user_id.eq(user.id)).exists().await?);
    assert_eq!(other_team.users().count().await?, 0);

    Ok(())
}
// @end-chisel-teams
