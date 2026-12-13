// @chisel-teams
use app::models::Team;
// @end-chisel-teams
use app::models::User;
// @chisel-email-verification
use laravel::auth::VerificationEmail;
use laravel::mail;
// @end-chisel-email-verification
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_screen_can_be_rendered(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register");
}

#[laravel::test]
async fn new_users_can_register(app: Application) -> laravel::Result<()> {
    // @chisel-email-verification
    let mail = mail::fake();
    // @end-chisel-email-verification

    app.post("/register")
        .json(json!({
            "name": "Test User",
            "email": "test@example.com",
            "password": "password",
            "password_confirmation": "password",
            // @chisel-terms
            "terms": app::features::TERMS_AND_PRIVACY_POLICY,
            // @end-chisel-terms
        }))
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    app.assert_database_has("users", json!({ "name": "Test User", "email": "test@example.com" }))
        .await;

    // @chisel-teams
    let user = User::first_where(User::email.eq("test@example.com"))
        .await?
        .expect("the user registered");
    let team = Team::first_where(Team::user_id.eq(user.id))
        .await?
        .expect("the user has a personal team");
    assert_eq!(team.name, "Test's Team");
    assert!(team.personal_team);
    // @end-chisel-teams

    // @chisel-email-verification
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);
    // @end-chisel-email-verification

    Ok(())
}

#[laravel::test]
async fn users_cannot_register_with_an_email_that_is_taken(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .form([
            ("name", "Test User"),
            ("email", user.email.as_str()),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

// @chisel-terms
#[laravel::test]
async fn the_terms_must_be_accepted_when_they_are_turned_on(app: Application) {
    let response = app
        .post("/register")
        .from("/register")
        .form([
            ("name", "Test User"),
            ("email", "test@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await;

    if app::features::TERMS_AND_PRIVACY_POLICY {
        response.assert_invalid(&["terms"]).assert_guest();
    } else {
        response.assert_redirect_to("/dashboard");
    }
}
// @end-chisel-terms
