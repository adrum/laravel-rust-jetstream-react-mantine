use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::jetstream;
use crate::models::{Team, TeamInvitation, TeamPolicy, User};

#[laravel::input]
#[validate(authenticated, form = "createTeam")]
pub struct CreateTeam {
    #[validate(required, max_length(255))]
    name: String,
}

#[laravel::input]
#[validate(authenticated, form = "updateTeamName")]
pub struct UpdateTeamName {
    #[validate(required, max_length(255))]
    name: String,
}

/// A team as its settings page shows it: with its owner, members, and pending invitations.
#[derive(Serialize)]
struct TeamDetails {
    #[serde(flatten)]
    team: Team,
    owner: Member,
    users: Vec<Member>,
    team_invitations: Vec<TeamInvitation>,
}

#[derive(Serialize)]
struct Member {
    #[serde(flatten)]
    user: User,
    #[serde(skip_serializing_if = "Option::is_none")]
    membership: Option<MembershipDetails>,
    // @chisel-profile-photos
    profile_photo_url: String,
    // @end-chisel-profile-photos
}

#[derive(Serialize)]
struct MembershipDetails {
    team_id: i64,
    user_id: i64,
    role: Option<String>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl Member {
    async fn new(user: User, membership: Option<MembershipDetails>) -> laravel::Result<Self> {
        Ok(Self {
            // @chisel-profile-photos
            profile_photo_url: user.profile_photo_url().await?,
            // @end-chisel-profile-photos
            user,
            membership,
        })
    }
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(TeamPolicy::create, ()).await?;

    Ok(inertia::render("Teams/Create", ()))
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<CreateTeam>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::create, ()).await?;

    let team = create!(Team {
        user_id: user.id,
        name: &form.name,
        personal_team: false,
    })
    .await?;

    user.switch_team(&team).await?;

    Ok(redirect!(dashboard::show))
}

pub async fn show(user: Authenticated<User>, team: Team) -> laravel::Result<Page> {
    user.authorize(TeamPolicy::view, &team).await?;

    let owner = Member::new(User::find_or_fail(team.user_id).await?, None).await?;

    let mut users = Vec::new();
    for member in team.users().joined().get().await? {
        let membership = MembershipDetails {
            team_id: team.id,
            user_id: member.id,
            role: member.join.role.clone(),
            created_at: member.join.created_at,
            updated_at: member.join.updated_at,
        };
        users.push(Member::new(member.model, Some(membership)).await?);
    }

    let team_invitations = team.team_invitations().get().await?;

    let permissions = json!({
        "canAddTeamMembers": user.can(TeamPolicy::add_team_member, &team).await?,
        "canDeleteTeam": user.can(TeamPolicy::delete, &team).await?,
        "canRemoveTeamMembers": user.can(TeamPolicy::remove_team_member, &team).await?,
        "canUpdateTeam": user.can(TeamPolicy::update, &team).await?,
        "canUpdateTeamMembers": user.can(TeamPolicy::update_team_member, &team).await?,
    });

    Ok(inertia::render(
        "Teams/Show",
        props! {
            team => TeamDetails { team, owner, users, team_invitations },
            availableRoles => jetstream::ROLES,
            availablePermissions => jetstream::PERMISSIONS,
            // @chisel-api
            defaultPermissions => jetstream::DEFAULT_PERMISSIONS,
            // @end-chisel-api
            permissions => permissions,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    mut team: Team,
    Valid(form): Valid<UpdateTeamName>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::update, &team).await?;

    update!(team { name: &form.name }).await?;

    Ok(Redirect::back().status(303))
}

pub async fn destroy(user: Authenticated<User>, team: Team) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::delete, &team).await?;

    if team.personal_team {
        invalid!(team => "You may not delete your personal team.");
    }

    team.purge().await?;

    Ok(redirect!(dashboard::show))
}
