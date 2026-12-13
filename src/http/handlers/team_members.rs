use laravel::mail;
use laravel::model::{create, joined};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::dashboard;
use crate::jetstream::ValidRole;
use crate::mail::TeamInvitationMail;
use crate::models::{Membership, Team, TeamInvitation, TeamPolicy, User};

#[laravel::input]
#[validate(authenticated, form = "addTeamMember")]
pub struct AddTeamMember {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, ValidRole)]
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTeamMemberRole {
    #[validate(required, ValidRole)]
    role: String,
}

/// Invites someone to the team by email.
pub async fn store(
    user: Authenticated<User>,
    team: Team,
    Valid(form): Valid<AddTeamMember>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::add_team_member, &team).await?;

    if team.has_user_with_email(&form.email).await? {
        invalid!(email => "This user already belongs to the team.");
    }

    let invited = TeamInvitation::query()
        .filter(TeamInvitation::team_id.eq(team.id) & TeamInvitation::email.eq(&form.email))
        .exists()
        .await?;

    if invited {
        invalid!(email => "This user has already been invited to the team.");
    }

    let invitation = create!(TeamInvitation {
        team_id: team.id,
        email: &form.email,
        role: Some(form.role.clone()),
    })
    .await?;

    mail::to(form.email.as_str())
        .send(TeamInvitationMail::new(&team, &invitation)?)
        .await?;

    Ok(Redirect::back().status(303))
}

pub async fn update(
    user: Authenticated<User>,
    team: Team,
    form: ValidRequest<UpdateTeamMemberRole>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::update_team_member, &team).await?;

    let member: User = form.request().model("user").await?;

    team.users()
        .update_join_row(
            &member,
            joined!(Membership {
                role: Some(form.role.clone())
            }),
        )
        .await?;

    Ok(Redirect::back().status(303))
}

/// Removes a member from the team, or lets a member leave it.
pub async fn destroy(user: Authenticated<User>, team: Team, request: Request) -> laravel::Result<Redirect> {
    let member: User = request.model("user").await?;

    if user.id != member.id {
        user.authorize(TeamPolicy::remove_team_member, &team).await?;
    }

    if member.id == team.user_id {
        invalid!(team => "You may not leave a team that you created.");
    }

    team.remove_user(&member).await?;

    if user.id == member.id {
        return Ok(redirect!(dashboard::show));
    }

    Ok(Redirect::back().status(303))
}
