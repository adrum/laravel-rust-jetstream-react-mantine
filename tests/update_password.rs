use app::models::User;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_password_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/user/password")
        .acting_as(&user)
        .from("/user/profile")
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/user/profile")
        .assert_session_has("status", "password-updated");

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(hash::check("new-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn the_current_password_must_be_correct(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/user/password")
        .acting_as(&user)
        .from("/user/profile")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid_in("updatePassword", &["current_password"]);

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(hash::check("password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn new_passwords_must_match(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/user/password")
        .acting_as(&user)
        .from("/user/profile")
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "wrong-password"),
        ])
        .await
        .assert_invalid_in("updatePassword", &["password"]);

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(hash::check("password", &user.password).await);

    Ok(())
}
