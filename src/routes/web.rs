use laravel::auth::{Authenticate, RedirectIfAuthenticated};
// @chisel-email-verification
use laravel::auth::RequireVerifiedEmail;
// @end-chisel-email-verification
use laravel::http::middleware::PreventRequestForgery;
// @chisel-email-verification-or-2fa-or-passkeys
use laravel::http::middleware::Throttle;
// @end-chisel-email-verification-or-2fa-or-passkeys
// @chisel-teams
use laravel::http::middleware::ValidateSignature;
// @end-chisel-teams
use laravel::prelude::*;
// @chisel-passkeys
use laravel_passkeys::handlers as passkeys;
// @end-chisel-passkeys

// @chisel-api
use crate::http::handlers::api_tokens;
// @end-chisel-api
// @chisel-email-verification
use crate::http::handlers::auth::email_verifications;
// @end-chisel-email-verification
// @chisel-registration
use crate::http::handlers::auth::registrations;
// @end-chisel-registration
// @chisel-2fa
use crate::http::handlers::auth::two_factor_challenges;
// @end-chisel-2fa
use crate::http::handlers::auth::{
    confirmed_password_statuses, password_confirmations, password_reset_links, password_resets, sessions,
};
// @chisel-terms
use crate::features;
use crate::http::handlers::{privacy_policy, terms_of_service};
// @end-chisel-terms
// @chisel-account-deletion
use crate::http::handlers::profile::current_user;
// @end-chisel-account-deletion
// @chisel-profile-photos
use crate::http::handlers::profile::profile_photos;
// @end-chisel-profile-photos
// @chisel-2fa
use crate::http::handlers::profile::{
    two_factor, two_factor_confirmations, two_factor_qr_codes, two_factor_recovery_codes, two_factor_secret_keys,
};
// @end-chisel-2fa
use crate::http::handlers::profile::{other_browser_sessions, passwords, profile_information, user_profile};
// @chisel-teams
use crate::http::handlers::{current_team, team_invitations, team_members, teams};
// @end-chisel-teams
use crate::http::handlers::{dashboard, welcome};
// @chisel-2fa-or-passkeys
use crate::http::middleware::require_password;
// @end-chisel-2fa-or-passkeys
// @chisel-passkeys
use crate::models::User;
// @end-chisel-passkeys

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // @chisel-terms
    if features::TERMS_AND_PRIVACY_POLICY {
        route.get("/terms-of-service", terms_of_service::show);
        route.get("/privacy-policy", privacy_policy::show);
    }
    // @end-chisel-terms

    route.middleware(RedirectIfAuthenticated).group(|route| {
        // @chisel-registration
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
        // @end-chisel-registration

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        // @chisel-2fa
        route.get("/two-factor-challenge", two_factor_challenges::create);
        route
            .post("/two-factor-challenge", two_factor_challenges::store)
            .middleware(Throttle::per_minute(5).bucket("two-factor"));
        // @end-chisel-2fa

        // @chisel-passkeys
        route
            .middleware(Throttle::per_minute(10).bucket("passkeys"))
            .group(|route| {
                route.get("/passkeys/login/options", passkeys::login_options::<User>);
                route.post("/passkeys/login", passkeys::login::<User>);
            });
        // @end-chisel-passkeys

        route.get("/forgot-password", password_reset_links::create);
        route.post("/forgot-password", password_reset_links::store);

        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        // @chisel-email-verification
        route.get("/email/verify", email_verifications::create);
        route
            .post("/email/verification-notification", email_verifications::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/email/verify/{id}/{hash}", email_verifications::show)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        // @end-chisel-email-verification

        route.get("/user/confirm-password", password_confirmations::create);
        route.post("/user/confirm-password", password_confirmations::store);
        route.get("/user/confirmed-password-status", confirmed_password_statuses::show);

        // @chisel-passkeys
        route
            .middleware(Throttle::per_minute(10).bucket("passkeys"))
            .group(|route| {
                route.get("/passkeys/confirm/options", passkeys::confirmation_options::<User>);
                route.post("/passkeys/confirm", passkeys::confirm::<User>);
            });
        // @end-chisel-passkeys

        route.get("/user/profile", user_profile::show);
        route.put("/user/profile-information", profile_information::update);
        route.put("/user/password", passwords::update);
        route.delete("/user/other-browser-sessions", other_browser_sessions::destroy);

        // @chisel-profile-photos
        if crate::features::PROFILE_PHOTOS {
            route.delete("/user/profile-photo", profile_photos::destroy);
        }
        // @end-chisel-profile-photos

        // @chisel-account-deletion
        route.delete("/user", current_user::destroy);
        // @end-chisel-account-deletion

        // @chisel-2fa-or-passkeys
        route.middleware(require_password).group(|route| {
            // @chisel-2fa
            route.post("/user/two-factor-authentication", two_factor::store);
            route.delete("/user/two-factor-authentication", two_factor::destroy);
            route.post(
                "/user/confirmed-two-factor-authentication",
                two_factor_confirmations::store,
            );
            route.get("/user/two-factor-qr-code", two_factor_qr_codes::show);
            route.get("/user/two-factor-secret-key", two_factor_secret_keys::show);
            route.get("/user/two-factor-recovery-codes", two_factor_recovery_codes::index);
            route.post("/user/two-factor-recovery-codes", two_factor_recovery_codes::store);
            // @end-chisel-2fa

            // @chisel-passkeys
            route.get("/user/passkeys/options", passkeys::registration_options::<User>);
            route.post("/user/passkeys", passkeys::store::<User>);
            route.delete("/user/passkeys/{passkey}", passkeys::destroy::<User>);
            // @end-chisel-passkeys
        });
        // @end-chisel-2fa-or-passkeys
    });

    route
        .middleware(Authenticate)
        // @chisel-email-verification
        .middleware(RequireVerifiedEmail)
        // @end-chisel-email-verification
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            // @chisel-api
            route.get("/user/api-tokens", api_tokens::index);
            route.post("/user/api-tokens", api_tokens::store);
            route.put("/user/api-tokens/{token}", api_tokens::update);
            route.delete("/user/api-tokens/{token}", api_tokens::destroy);
            // @end-chisel-api

            // @chisel-teams
            route.get("/teams/create", teams::create);
            route.post("/teams", teams::store);
            route.get("/teams/{team}", teams::show);
            route.put("/teams/{team}", teams::update);
            route.delete("/teams/{team}", teams::destroy);
            route.put("/current-team", current_team::update);
            route.post("/teams/{team}/members", team_members::store);
            route.put("/teams/{team}/members/{user}", team_members::update);
            route.delete("/teams/{team}/members/{user}", team_members::destroy);
            route
                .get("/team-invitations/{team_invitation}", team_invitations::show)
                .middleware(ValidateSignature);
            route.delete("/team-invitations/{team_invitation}", team_invitations::destroy);
            // @end-chisel-teams
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
