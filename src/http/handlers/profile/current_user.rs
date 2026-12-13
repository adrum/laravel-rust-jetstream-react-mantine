use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteUser {
    #[validate(required)]
    password: Password,
}

/// Deletes the user's account, with the teams they own.
pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<DeleteUser>,
) -> laravel::Result<HttpResponse> {
    if !auth.check_password(&form.password).await? {
        invalid!(password => "The password is incorrect.");
    }

    delete_user(user).await?;

    auth.logout().await?;

    inertia::location("/")
}

pub async fn delete_user(user: User) -> laravel::Result<()> {
    user.delete().await
}
