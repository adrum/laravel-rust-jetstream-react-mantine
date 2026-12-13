use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::profile::two_factor as two_factor_setup;
use crate::models::User;
use crate::two_factor;

#[laravel::input]
#[validate(authenticated, form = "confirmTwoFactorAuthentication")]
pub struct ConfirmTwoFactor {
    #[validate(required)]
    code: String,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    if !two_factor::verify(&user, &form.code).await? {
        // Keep the setup going while the user tries another code.
        two_factor_setup::continue_setting_up(&session);

        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    update!(user {
        two_factor_confirmed_at: laravel::now()
    })
    .await?;

    Ok(Redirect::back())
}
