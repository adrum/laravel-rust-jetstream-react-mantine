// @chisel-email-verification
use laravel::auth::EmailVerification;
// @end-chisel-email-verification
use laravel::model::update;
use laravel::prelude::*;
// @chisel-email-verification
use laravel::time::Timestamp;
// @end-chisel-email-verification

use crate::models::User;

#[laravel::input]
#[validate(authenticated, form = "updateProfileInformation")]
pub struct UpdateProfileInformation {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    // @chisel-email-verification
    verification: EmailVerification<User>,
    // @end-chisel-email-verification
    Valid(form): Valid<UpdateProfileInformation>,
) -> laravel::Result<Redirect> {
    // @chisel-email-verification
    if form.email != user.email {
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None::<Timestamp>,
        })
        .await?;

        verification.send_link(&user).await?;

        return Ok(Redirect::back().with("status", "profile-information-updated"));
    }
    // @end-chisel-email-verification

    update!(user {
        name: &form.name,
        email: &form.email,
    })
    .await?;

    Ok(Redirect::back().with("status", "profile-information-updated"))
}
