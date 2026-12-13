use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_confirm_password_screen_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ConfirmPassword");

    Ok(())
}

#[laravel::test]
async fn password_confirmation_requires_authentication(app: Application) {
    app.get("/user/confirm-password").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_password_can_be_confirmed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect()
        .assert_valid(&["password"])
        .assert_session_present("auth.password_confirmed_at");

    Ok(())
}

#[laravel::test]
async fn the_password_can_be_confirmed_from_javascript(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .json(json!({ "password": "password" }))
        .await
        .assert_status(201);

    app.post("/user/confirm-password")
        .acting_as(&user)
        .json(json!({ "password": "wrong-password" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.password.0", "The provided password was incorrect.");

    Ok(())
}

#[laravel::test]
async fn the_confirmation_status_reports_whether_the_password_was_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirmed-password-status")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "confirmed": false }));

    app.get("/user/confirmed-password-status")
        .acting_as(&user)
        .with_session(json!({ "auth": { "password_confirmed_at": laravel::now().timestamp().as_second() } }))
        .await
        .assert_ok()
        .assert_json(json!({ "confirmed": true }));

    Ok(())
}

#[laravel::test]
async fn the_password_is_not_confirmed_with_an_invalid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"])
        .assert_session_missing("auth.password_confirmed_at");

    Ok(())
}
