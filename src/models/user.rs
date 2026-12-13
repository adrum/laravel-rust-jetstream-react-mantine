use laravel::auth::{Authenticatable, RememberToken};
// @chisel-email-verification
use laravel::auth::MustVerifyEmail;
// @end-chisel-email-verification
// @chisel-2fa
use laravel::crypt::Encrypted;
// @end-chisel-2fa
use laravel::hash::PasswordHash;
// @chisel-profile-photos
use laravel::http::UploadedFile;
// @end-chisel-profile-photos
use laravel::mail::Address;
// @chisel-teams
use laravel::model::{BelongsToMany, HasMany, update};
// @end-chisel-teams
use laravel::model::{Faker, IntoCreate, create, factory, model};
// @chisel-profile-photos
use laravel::storage;
// @end-chisel-profile-photos
use laravel::time::Timestamp;

// @chisel-teams
use crate::jetstream::{self, Role};
use crate::models::{Membership, Team};
// @end-chisel-teams

#[model]
#[derive(Authenticatable)]
// @chisel-email-verification
#[derive(MustVerifyEmail)]
// @end-chisel-email-verification
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    // @chisel-2fa
    #[serde(skip)]
    pub two_factor_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub two_factor_recovery_codes: Option<Encrypted<Vec<String>>>,
    #[serde(skip)]
    pub two_factor_confirmed_at: Option<Timestamp>,
    // @end-chisel-2fa
    // @chisel-teams
    pub current_team_id: Option<i64>,
    // @end-chisel-teams
    // @chisel-profile-photos
    pub profile_photo_path: Option<String>,
    // @end-chisel-profile-photos
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    // @chisel-teams
    #[has_many]
    pub owned_teams: HasMany<Team>,
    #[belongs_to_many]
    pub teams: BelongsToMany<Team, Membership>,
    // @end-chisel-teams
}

impl User {
    // @chisel-2fa
    /// Whether the user has finished setting up two-factor authentication, so logging in asks
    /// for a code.
    pub fn has_enabled_two_factor_authentication(&self) -> bool {
        self.two_factor_secret.is_some() && self.two_factor_confirmed_at.is_some()
    }
    // @end-chisel-2fa

    // @chisel-profile-photos
    /// Stores the photo on the public disk, in place of the user's current photo.
    pub async fn update_profile_photo(&mut self, photo: &UploadedFile) -> laravel::Result<()> {
        let previous = self.profile_photo_path.clone();
        let path = photo.store("profile-photos").disk("public").await?;

        laravel::model::update!(self {
            profile_photo_path: Some(path)
        })
        .await?;

        if let Some(previous) = previous {
            storage::disk("public")?.delete(&previous).await?;
        }

        Ok(())
    }

    pub async fn delete_profile_photo(&mut self) -> laravel::Result<()> {
        let Some(path) = self.profile_photo_path.clone() else {
            return Ok(());
        };

        storage::disk("public")?.delete(&path).await?;

        laravel::model::update!(self {
            profile_photo_path: None::<String>
        })
        .await?;

        Ok(())
    }

    /// The URL of the user's photo, or of an avatar made from their initials.
    pub async fn profile_photo_url(&self) -> laravel::Result<String> {
        if let Some(path) = &self.profile_photo_path {
            return storage::disk("public")?.url(path).await;
        }

        let initials: Vec<String> = self
            .name
            .split(' ')
            .filter_map(|word| word.chars().next())
            .map(String::from)
            .collect();

        Ok(format!(
            "https://ui-avatars.com/api/?name={}&color=7F9CF5&background=EBF4FF",
            url_encode(initials.join(" ").trim())
        ))
    }
    // @end-chisel-profile-photos

    // @chisel-teams
    pub fn owns_team(&self, team: &Team) -> bool {
        self.id == team.user_id
    }

    /// Whether the user owns the team or is one of its members.
    pub async fn belongs_to_team(&self, team: &Team) -> laravel::Result<bool> {
        if self.owns_team(team) {
            return Ok(true);
        }

        self.teams().query().filter(Team::id.eq(team.id)).exists().await
    }

    /// The teams the user owns or belongs to, by name.
    pub async fn all_teams(&self) -> laravel::Result<Vec<Team>> {
        let mut teams = self.owned_teams().get().await?;
        teams.extend(self.teams().get().await?);
        teams.sort_by(|a, b| a.name.cmp(&b.name));
        teams.dedup_by_key(|team| team.id);

        Ok(teams)
    }

    pub async fn personal_team(&self) -> laravel::Result<Option<Team>> {
        self.owned_teams().filter(Team::personal_team.eq(true)).first().await
    }

    /// The team the user is working in, which starts as their personal team.
    pub async fn current_team(&mut self) -> laravel::Result<Option<Team>> {
        if let Some(id) = self.current_team_id
            && let Some(team) = Team::find(id).await?
        {
            return Ok(Some(team));
        }

        let Some(team) = self.personal_team().await? else {
            return Ok(None);
        };

        self.switch_team(&team).await?;

        Ok(Some(team))
    }

    /// Makes the team the user's current team, unless they don't belong to it.
    pub async fn switch_team(&mut self, team: &Team) -> laravel::Result<bool> {
        if !self.belongs_to_team(team).await? {
            return Ok(false);
        }

        update!(self {
            current_team_id: Some(team.id)
        })
        .await?;

        Ok(true)
    }

    /// The user's role on the team: `None` for the owner, who may do anything, and for users
    /// who aren't members or whose role no longer exists.
    pub async fn team_role(&self, team: &Team) -> laravel::Result<Option<&'static Role>> {
        let membership = self.teams().joined().find(team.id).await?;

        Ok(membership
            .and_then(|team| team.join.role.clone())
            .and_then(|role| jetstream::find_role(&role)))
    }

    /// The user's permissions on the team, where `*` means every permission.
    pub async fn team_permissions(&self, team: &Team) -> laravel::Result<Vec<&'static str>> {
        if self.owns_team(team) {
            return Ok(vec!["*"]);
        }

        Ok(self
            .team_role(team)
            .await?
            .map(|role| role.permissions.to_vec())
            .unwrap_or_default())
    }

    pub async fn has_team_permission(&self, team: &Team, permission: &str) -> laravel::Result<bool> {
        if self.owns_team(team) {
            return Ok(true);
        }

        let permissions = self.team_permissions(team).await?;

        Ok(permissions.contains(&permission)
            || permissions.contains(&"*")
            || (permission.ends_with(":create") && permissions.contains(&"*:create"))
            || (permission.ends_with(":update") && permissions.contains(&"*:update")))
    }
    // @end-chisel-teams
}

// @chisel-profile-photos
fn url_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
// @end-chisel-profile-photos

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    // @chisel-teams
    /// Gives the user a personal team, as registering does.
    pub fn with_personal_team(self) -> Self {
        self.after_creating(|user| async move {
            Team::create_personal_team(&user).await?;

            Ok(())
        })
    }
    // @end-chisel-teams
}
