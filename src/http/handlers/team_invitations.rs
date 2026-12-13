use laravel::model::joined;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::models::{Membership, Team, TeamInvitation, TeamPolicy, User};

/// Accepts an invitation from the link in its email, adding the invited user to the team.
pub async fn show(invitation: TeamInvitation) -> laravel::Result<Redirect> {
    let team = Team::find_or_fail(invitation.team_id).await?;

    let Some(member) = User::first_where(User::email.eq(&invitation.email)).await? else {
        invalid!(email => "We were unable to find a registered user with this email address.");
    };

    if team.has_user_with_email(&member.email).await? {
        invalid!(email => "This user already belongs to the team.");
    }

    team.users()
        .attach((
            &member,
            joined!(Membership {
                role: invitation.role.clone()
            }),
        ))
        .await?;

    invitation.delete().await?;

    Ok(redirect!(dashboard::show).with(
        "flash",
        json!({
            "banner": format!("Great! You have accepted the invitation to join the {} team.", team.name),
            "bannerStyle": "success",
        }),
    ))
}

/// Cancels an invitation.
pub async fn destroy(user: Authenticated<User>, invitation: TeamInvitation) -> laravel::Result<Redirect> {
    let team = Team::find_or_fail(invitation.team_id).await?;

    user.authorize(TeamPolicy::remove_team_member, &team).await?;

    invitation.delete().await?;

    Ok(Redirect::back().status(303))
}
