use laravel::auth::policy;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Membership, TeamInvitation, User};

#[model]
pub struct Team {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub personal_team: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub owner: BelongsTo<User>,
    #[belongs_to_many]
    pub users: BelongsToMany<User, Membership>,
    #[has_many]
    pub team_invitations: HasMany<TeamInvitation>,
}

impl Team {
    /// Creates the team that every user starts with, named after their first name.
    pub async fn create_personal_team(user: &User) -> laravel::Result<Team> {
        let first_name = user.name.split(' ').next().unwrap_or_default();

        create!(Team {
            user_id: user.id,
            name: format!("{first_name}'s Team"),
            personal_team: true,
        })
        .await
    }

    /// Whether a user with the email address owns the team or is one of its members.
    pub async fn has_user_with_email(&self, email: &str) -> laravel::Result<bool> {
        let owner = User::find_or_fail(self.user_id).await?;

        if owner.email == email {
            return Ok(true);
        }

        self.users().query().filter(User::email.eq(email)).exists().await
    }

    /// Removes the user from the team, and from the team as their current team.
    pub async fn remove_user(&self, user: &User) -> laravel::Result<()> {
        User::query()
            .filter(User::id.eq(user.id) & User::current_team_id.eq(self.id))
            .update_values(laravel::db::values! { current_team_id: None::<i64> })
            .await?;

        self.users().detach(user).await?;

        Ok(())
    }

    /// Deletes the team, after taking it away from everyone working in it.
    pub async fn purge(self) -> laravel::Result<()> {
        User::query()
            .filter(User::current_team_id.eq(self.id))
            .update_values(laravel::db::values! { current_team_id: None::<i64> })
            .await?;

        self.users().sync(Vec::<i64>::new()).await?;

        self.delete().await
    }
}

#[factory(Team)]
pub struct TeamFactory;

impl TeamFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Team> {
        create!(Team {
            owner: User::factory(),
            name: fake.company(),
            personal_team: true,
        })
    }
}

pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub async fn view(user: &User, team: &Team) -> laravel::Result<bool> {
        user.belongs_to_team(team).await
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, team: &Team) -> bool {
        user.owns_team(team)
    }

    pub fn add_team_member(user: &User, team: &Team) -> bool {
        user.owns_team(team)
    }

    pub fn update_team_member(user: &User, team: &Team) -> bool {
        user.owns_team(team)
    }

    pub fn remove_team_member(user: &User, team: &Team) -> bool {
        user.owns_team(team)
    }

    pub fn delete(user: &User, team: &Team) -> bool {
        user.owns_team(team)
    }
}
