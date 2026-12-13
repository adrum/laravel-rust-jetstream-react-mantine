use app::models::User;
// @chisel-email-verification
use laravel::auth::VerificationEmail;
use laravel::mail;
// @end-chisel-email-verification
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_profile_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile/Show")
        // @chisel-2fa
        .equals("confirmsTwoFactorAuthentication", true)
        // @end-chisel-2fa
        .has("sessions");

    Ok(())
}

#[laravel::test]
async fn profile_information_can_be_updated(app: Application) -> laravel::Result<()> {
    // @chisel-email-verification
    let mail = mail::fake();
    // @end-chisel-email-verification
    let user = User::factory().create().await?;

    app.put("/user/profile-information")
        .acting_as(&user)
        .from("/user/profile")
        .form([("name", "Test Name"), ("email", "test@example.com")])
        .await
        .assert_redirect_to("/user/profile")
        .assert_session_has("status", "profile-information-updated");

    let user = User::find(user.id).await?.expect("the user exists");

    assert_eq!(user.name, "Test Name");
    assert_eq!(user.email, "test@example.com");

    // @chisel-email-verification
    assert!(user.email_verified_at.is_none());
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);
    // @end-chisel-email-verification

    Ok(())
}

#[laravel::test]
async fn the_email_verification_status_is_unchanged_when_the_email_is_unchanged(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/user/profile-information")
        .acting_as(&user)
        .from("/user/profile")
        .form([("name", "Test Name"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/user/profile");

    let user = User::find(user.id).await?.expect("the user exists");

    assert_eq!(user.name, "Test Name");
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn profile_information_errors_belong_to_the_profile_form(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.put("/user/profile-information")
        .acting_as(&user)
        .from("/user/profile")
        .form([("name", ""), ("email", other.email.as_str())])
        .await
        .assert_invalid_in("updateProfileInformation", &["name", "email"]);

    Ok(())
}
