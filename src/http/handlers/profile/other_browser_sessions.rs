use laravel::auth::Auth;
use laravel::config::session::Driver;
use laravel::db::{self, col};
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct LogoutOtherBrowserSessions {
    #[validate(required)]
    password: Password,
}

/// Logs the user out of every other browser and device.
pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<LogoutOtherBrowserSessions>,
) -> laravel::Result<Redirect> {
    if !auth.check_password(&form.password).await? {
        invalid!(password => "The password is incorrect.");
    }

    // A new hash of the same password signs out every other session and "remember me" cookie.
    auth.update_password(&form.password).await?;

    let config = &laravel::config().session;

    if config.driver == Driver::Database {
        let mut query = db::table(config.table.as_str());

        if let Some(connection) = &config.connection {
            query = query.connection(connection.as_str());
        }

        query
            .filter(col("user_id").eq(user.id) & col("id").ne(session.id()))
            .delete()
            .await?;
    }

    Ok(Redirect::back().status(303))
}
