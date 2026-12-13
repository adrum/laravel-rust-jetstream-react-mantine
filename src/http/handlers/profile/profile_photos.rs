use laravel::prelude::*;

use crate::models::User;

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    user.delete_profile_photo().await?;

    Ok(Redirect::back().status(303).with("status", "profile-photo-deleted"))
}
