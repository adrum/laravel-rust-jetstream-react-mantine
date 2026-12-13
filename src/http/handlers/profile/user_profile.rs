use laravel::config::session::Driver;
use laravel::db::{self, FromRow, col};
use laravel::inertia::{self, Page, props};
// @chisel-2fa
use laravel::model::update;
// @end-chisel-2fa
use laravel::prelude::*;
use laravel::time::Timestamp;
// @chisel-passkeys
use laravel_passkeys::Passkeys;
// @end-chisel-passkeys
use serde::Serialize;

// @chisel-2fa
use crate::http::handlers::profile::two_factor;
// @end-chisel-2fa
use crate::models::User;

/// One of the user's sessions, as the profile page lists them.
#[derive(Serialize)]
pub struct BrowserSession {
    agent: Agent,
    ip_address: Option<String>,
    is_current_device: bool,
    last_active: String,
}

#[derive(Serialize)]
struct Agent {
    is_desktop: bool,
    platform: Option<&'static str>,
    browser: Option<&'static str>,
}

#[derive(FromRow)]
struct SessionRow {
    id: String,
    ip_address: Option<String>,
    user_agent: Option<String>,
    last_activity: Timestamp,
}

// @chisel-passkeys
#[derive(Serialize)]
struct PasskeySummary {
    id: i64,
    name: String,
    authenticator: Option<&'static str>,
    created_at_diff: String,
    last_used_at_diff: Option<String>,
}
// @end-chisel-passkeys

pub async fn show(
    Authenticated(user): Authenticated<User>,
    // @chisel-passkeys
    passkeys: Inject<Passkeys<User>>,
    // @end-chisel-passkeys
    session: Session,
) -> laravel::Result<Page> {
    // @chisel-2fa
    let mut user = user;
    // A setup the user walked away from before confirming a code shouldn't linger.
    if user.two_factor_secret.is_some()
        && user.two_factor_confirmed_at.is_none()
        && !two_factor::is_being_set_up(&session)
    {
        update!(user {
            two_factor_secret: None::<String>,
            two_factor_recovery_codes: None::<Vec<String>>,
            two_factor_confirmed_at: None::<Timestamp>,
        })
        .await?;
    }
    // @end-chisel-2fa

    // @chisel-passkeys
    let mut passkeys = passkeys.passkeys_of(&user).await?;
    passkeys.reverse();
    let passkeys: Vec<PasskeySummary> = passkeys
        .iter()
        .map(|passkey| PasskeySummary {
            id: passkey.id,
            name: passkey.name.clone(),
            authenticator: passkey.authenticator(),
            created_at_diff: passkey.created_at.for_humans(),
            last_used_at_diff: passkey.last_used_at.map(|used_at| used_at.for_humans()),
        })
        .collect();
    // @end-chisel-passkeys

    Ok(inertia::render(
        "Profile/Show",
        props! {
            // @chisel-2fa
            confirmsTwoFactorAuthentication => true,
            // @end-chisel-2fa
            sessions => sessions(&user, &session).await?,
            // @chisel-passkeys
            canManagePasskeys => true,
            passkeys => passkeys,
            // @end-chisel-passkeys
        },
    ))
}

/// The user's sessions, most recently active first. Only the `database` session driver keeps
/// a list of them.
async fn sessions(user: &User, current: &Session) -> laravel::Result<Vec<BrowserSession>> {
    let config = &laravel::config().session;

    if config.driver != Driver::Database {
        return Ok(Vec::new());
    }

    let mut query = db::table(config.table.as_str());

    if let Some(connection) = &config.connection {
        query = query.connection(connection.as_str());
    }

    let rows: Vec<SessionRow> = query
        .filter(col("user_id").eq(user.id))
        .order_by(col("last_activity").desc())
        .get()
        .await?;

    let current = current.id();

    Ok(rows
        .into_iter()
        .map(|row| BrowserSession {
            agent: Agent::parse(row.user_agent.as_deref().unwrap_or_default()),
            ip_address: row.ip_address,
            is_current_device: row.id == current,
            last_active: row.last_activity.for_humans(),
        })
        .collect())
}

impl Agent {
    /// Reads the platform and browser from a user agent, as far as the profile page needs them.
    fn parse(user_agent: &str) -> Self {
        let platform = [
            ("Windows", "Windows"),
            ("iPhone", "iOS"),
            ("iPad", "iOS"),
            ("Android", "AndroidOS"),
            ("Mac OS X", "OS X"),
            ("CrOS", "ChromeOS"),
            ("Linux", "Linux"),
        ]
        .into_iter()
        .find(|(needle, _)| user_agent.contains(needle))
        .map(|(_, name)| name);

        let browser = [
            ("Edg", "Edge"),
            ("OPR", "Opera"),
            ("Opera", "Opera"),
            ("Firefox", "Firefox"),
            ("FxiOS", "Firefox"),
            ("Chrome", "Chrome"),
            ("CriOS", "Chrome"),
            ("Safari", "Safari"),
        ]
        .into_iter()
        .find(|(needle, _)| user_agent.contains(needle))
        .map(|(_, name)| name);

        let is_mobile = ["Mobile", "Android", "iPhone", "iPad", "Tablet"]
            .iter()
            .any(|needle| user_agent.contains(needle));

        Self {
            is_desktop: !user_agent.is_empty() && !is_mobile,
            platform,
            browser,
        }
    }
}
