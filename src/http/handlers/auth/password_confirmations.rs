use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::dashboard;
use crate::http::middleware::confirm_password;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/ConfirmPassword", ())
}

pub async fn store(auth: Auth<User>, form: ValidRequest<ConfirmPassword>) -> laravel::Result<Response> {
    if !auth.check_password(&form.password).await? {
        invalid!(password => "The provided password was incorrect.");
    }

    let intended = confirm_password(form.request().session()?);

    if form.request().wants_json() {
        return Ok(StatusCode::CREATED.into_response());
    }

    Ok(match intended {
        Some(intended) => Redirect::to(intended),
        None => redirect!(dashboard::show),
    }
    .into_response())
}
