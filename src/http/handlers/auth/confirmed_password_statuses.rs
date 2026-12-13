use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::middleware::recently_confirmed;

/// Whether the user confirmed their password recently enough to skip confirming it again.
pub async fn show(session: Session) -> Json<Value> {
    Json(json!({ "confirmed": recently_confirmed(&session) }))
}
