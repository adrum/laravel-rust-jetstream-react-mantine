use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Team;

/// An invitation for someone to join a team, which they accept from the email it sends.
#[model]
pub struct TeamInvitation {
    pub id: i64,
    pub team_id: i64,
    pub email: String,
    pub role: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub team: BelongsTo<Team>,
}
