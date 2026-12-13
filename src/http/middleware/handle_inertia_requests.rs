use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::features;
// @chisel-teams
use crate::models::Team;
// @end-chisel-teams
use crate::models::User;

pub struct HandleInertiaRequests;

/// The features the frontend shows, as Jetstream shares them.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Jetstream {
    // @chisel-teams
    can_create_teams: bool,
    // @end-chisel-teams
    // @chisel-2fa
    can_manage_two_factor_authentication: bool,
    // @end-chisel-2fa
    can_update_password: bool,
    can_update_profile_information: bool,
    // @chisel-email-verification
    has_email_verification: bool,
    // @end-chisel-email-verification
    flash: Value,
    // @chisel-account-deletion
    has_account_deletion_features: bool,
    // @end-chisel-account-deletion
    // @chisel-api
    has_api_features: bool,
    // @end-chisel-api
    // @chisel-teams
    has_team_features: bool,
    // @end-chisel-teams
    // @chisel-terms
    has_terms_and_privacy_policy_feature: bool,
    // @end-chisel-terms
    manages_profile_photos: bool,
}

#[derive(Serialize)]
struct SharedUser {
    #[serde(flatten)]
    user: User,
    // @chisel-teams
    all_teams: Vec<Team>,
    current_team: Option<Team>,
    // @end-chisel-teams
    // @chisel-profile-photos
    profile_photo_url: String,
    // @end-chisel-profile-photos
    // @chisel-2fa
    two_factor_enabled: bool,
    // @end-chisel-2fa
}

impl SharedUser {
    async fn new(user: User) -> laravel::Result<Self> {
        // @chisel-teams
        let mut user = user;
        let current_team = user.current_team().await?;
        let all_teams = user.all_teams().await?;
        // @end-chisel-teams

        Ok(Self {
            // @chisel-teams
            all_teams,
            current_team,
            // @end-chisel-teams
            // @chisel-profile-photos
            profile_photo_url: user.profile_photo_url().await?,
            // @end-chisel-profile-photos
            // @chisel-2fa
            two_factor_enabled: user.two_factor_secret.is_some(),
            // @end-chisel-2fa
            user,
        })
    }
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = match request.user::<User>().await? {
            Some(user) => Some(SharedUser::new(user).await?),
            None => None,
        };
        let session = request.session().ok();

        let jetstream = Jetstream {
            // @chisel-teams
            can_create_teams: user.is_some(),
            // @end-chisel-teams
            // @chisel-2fa
            can_manage_two_factor_authentication: true,
            // @end-chisel-2fa
            can_update_password: true,
            can_update_profile_information: true,
            // @chisel-email-verification
            has_email_verification: true,
            // @end-chisel-email-verification
            flash: session
                .and_then(|session| session.get::<Value>("flash"))
                .unwrap_or_else(|| json!({})),
            // @chisel-account-deletion
            has_account_deletion_features: true,
            // @end-chisel-account-deletion
            // @chisel-api
            has_api_features: true,
            // @end-chisel-api
            // @chisel-teams
            has_team_features: true,
            // @end-chisel-teams
            // @chisel-terms
            has_terms_and_privacy_policy_feature: features::TERMS_AND_PRIVACY_POLICY,
            // @end-chisel-terms
            manages_profile_photos: features::PROFILE_PHOTOS,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            jetstream => jetstream,
            auth => json!({ "user": user }),
            status => session.and_then(|session| session.get::<String>("status")),
        })
    }
}
