use laravel::mail::{Mailable, Message};
use laravel::prelude::*;
use laravel::url;
use laravel::view::{data, view};

// @chisel-registration
use crate::http::handlers::auth::registrations;
// @end-chisel-registration
use crate::http::handlers::team_invitations;
use crate::models::{Team, TeamInvitation};

/// Invites someone to join a team, with a signed link that accepts the invitation.
pub struct TeamInvitationMail {
    pub team_name: String,
    pub accept_url: String,
    // @chisel-registration
    pub register_url: String,
    // @end-chisel-registration
}

impl TeamInvitationMail {
    pub fn new(team: &Team, invitation: &TeamInvitation) -> laravel::Result<Self> {
        Ok(Self {
            team_name: team.name.clone(),
            accept_url: url::signed_route(team_invitations::show, invitation)?,
            // @chisel-registration
            register_url: route!(registrations::create)?,
            // @end-chisel-registration
        })
    }
}

impl Mailable for TeamInvitationMail {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new().subject("Team Invitation").view(view(
            "mail.team-invitation",
            data! {
                team_name => self.team_name,
                accept_url => self.accept_url,
                // @chisel-registration
                register_url => self.register_url,
                // @end-chisel-registration
            },
        )))
    }
}
