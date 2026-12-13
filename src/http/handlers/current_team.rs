use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::{Team, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchTeam {
    team_id: i64,
}

/// Switches the team the user is working in.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<SwitchTeam>,
) -> laravel::Result<Redirect> {
    let team = Team::find_or_fail(form.team_id).await?;

    if !user.switch_team(&team).await? {
        laravel::abort!(403);
    }

    Ok(redirect!(dashboard::show).status(303))
}
