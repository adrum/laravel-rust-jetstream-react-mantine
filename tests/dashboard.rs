use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_visit_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("auth.user.email", user.email.as_str())
        // @chisel-2fa
        .equals("auth.user.two_factor_enabled", false)
        // @end-chisel-2fa
        .missing("auth.user.password");

    Ok(())
}

#[laravel::test]
async fn pages_share_the_enabled_features(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("jetstream.canUpdatePassword", true)
        .equals("jetstream.canUpdateProfileInformation", true)
        // @chisel-api
        .equals("jetstream.hasApiFeatures", true)
        // @end-chisel-api
        // @chisel-teams
        .equals("jetstream.hasTeamFeatures", true)
        .equals("jetstream.canCreateTeams", true)
        // @end-chisel-teams
        // @chisel-account-deletion
        .equals("jetstream.hasAccountDeletionFeatures", true)
        // @end-chisel-account-deletion
        .equals("jetstream.managesProfilePhotos", app::features::PROFILE_PHOTOS)
        .has("jetstream.flash");

    Ok(())
}
