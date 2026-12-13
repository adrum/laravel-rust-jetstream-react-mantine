// @chisel-email-verification
use laravel::auth::EmailVerification;
// @end-chisel-email-verification
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;
// @chisel-terms
use laravel::validation::invalid;
// @end-chisel-terms

// @chisel-terms
use crate::features;
// @end-chisel-terms
use crate::http::handlers::dashboard;
// @chisel-teams
use crate::models::Team;
// @end-chisel-teams
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    // @chisel-terms
    #[serde(default)]
    terms: bool,
    // @end-chisel-terms
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", ())
}

pub async fn store(
    auth: Auth<User>,
    // @chisel-email-verification
    verification: EmailVerification<User>,
    // @end-chisel-email-verification
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    // @chisel-terms
    if features::TERMS_AND_PRIVACY_POLICY && !form.terms {
        invalid!(terms => "The terms field must be accepted.");
    }
    // @end-chisel-terms

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    // @chisel-teams
    Team::create_personal_team(&user).await?;
    // @end-chisel-teams

    auth.login(&user).await?;

    // @chisel-email-verification
    verification.send_link(&user).await?;
    // @end-chisel-email-verification

    Ok(redirect!(dashboard::show))
}
