use app::mail::TeamInvitationMail;
use app::models::{Team, TeamInvitation, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn team_members_can_be_invited_to_a_team(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().with_personal_team().create().await?;
    let team = user.personal_team().await?.expect("the user has a team");

    app.post(format!("/teams/{}/members", team.id))
        .acting_as(&user)
        .form([("email", "test@example.com"), ("role", "admin")])
        .await
        .assert_redirect()
        .assert_valid(&["email", "role"]);

    mail.assert_sent_where::<TeamInvitationMail>(|sent| {
        sent.has_to("test@example.com") && sent.mailable().team_name == team.name
    });

    assert_eq!(team.team_invitations().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn team_member_invitations_can_be_cancelled(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;
    let team = user.personal_team().await?.expect("the user has a team");
    let invitation = create!(TeamInvitation {
        team_id: team.id,
        email: "test@example.com",
        role: Some("admin".to_owned()),
    })
    .await?;

    app.delete(format!("/team-invitations/{}", invitation.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(team.team_invitations().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn people_on_the_team_or_already_invited_cant_be_invited(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_personal_team().create().await?;
    let team = user.personal_team().await?.expect("the user has a team");
    create!(TeamInvitation {
        team_id: team.id,
        email: "invited@example.com",
        role: Some("admin".to_owned()),
    })
    .await?;

    for email in [user.email.as_str(), "invited@example.com"] {
        app.post(format!("/teams/{}/members", team.id))
            .acting_as(&user)
            .from(&format!("/teams/{}", team.id))
            .form([("email", email), ("role", "admin")])
            .await
            .assert_invalid_in("addTeamMember", &["email"]);
    }

    app.post(format!("/teams/{}/members", team.id))
        .acting_as(&user)
        .from(&format!("/teams/{}", team.id))
        .form([("email", "new@example.com"), ("role", "owner")])
        .await
        .assert_invalid_in("addTeamMember", &["role"]);

    Ok(())
}

#[laravel::test]
async fn invitations_can_be_accepted_from_the_signed_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let invited = User::factory().with_personal_team().create().await?;

    app.post(format!("/teams/{}/members", team.id))
        .acting_as(&owner)
        .form([("email", invited.email.as_str()), ("role", "editor")])
        .await
        .assert_redirect();

    let sent = mail.sent::<TeamInvitationMail>();
    let link = sent[0].mailable().accept_url.clone();

    app.get(link.as_str())
        .acting_as(&invited)
        .await
        .assert_redirect_to("/dashboard")
        .assert_session_has(
            "flash.banner",
            format!(
                "Great! You have accepted the invitation to join the {} team.",
                team.name
            ),
        );

    let role = invited.team_role(&team).await?.expect("the invited user is a member");
    assert_eq!(role.key, "editor");
    assert_eq!(team.team_invitations().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn invitation_links_must_be_signed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_personal_team().create().await?;
    let team = owner.personal_team().await?.expect("the owner has a team");
    let invitation = create!(TeamInvitation {
        team_id: team.id,
        email: "test@example.com",
        role: None::<String>,
    })
    .await?;

    app.get(format!("/team-invitations/{}", invitation.id))
        .acting_as(&owner)
        .await
        .assert_status(403);

    assert!(Team::find(team.id).await?.is_some());

    Ok(())
}
