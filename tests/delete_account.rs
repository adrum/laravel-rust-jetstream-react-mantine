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
