use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
// @chisel-api
use crate::models::PersonalAccessToken;
// @end-chisel-api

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
    // @chisel-teams
    user.teams().sync(Vec::<i64>::new()).await?;

    for team in user.owned_teams().get().await? {
        team.purge().await?;
    }
    // @end-chisel-teams

    // @chisel-profile-photos
    let mut user = user;
    user.delete_profile_photo().await?;
    // @end-chisel-profile-photos

    // @chisel-api
    PersonalAccessToken::query()
        .filter(PersonalAccessToken::user_id.eq(user.id))
        .delete()
        .await?;
    // @end-chisel-api

    user.delete().await
}
