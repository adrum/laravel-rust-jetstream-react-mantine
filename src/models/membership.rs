use laravel::model::join_row;
use laravel::time::Timestamp;

/// A user's membership of a team they don't own, with the role they have on it.
#[join_row(table = "team_user")]
pub struct Membership {
    pub role: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
