use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::{PersonalAccessToken, User};

/// Authenticates API requests by the personal access token in their `Authorization: Bearer`
/// header.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(mut token) = PersonalAccessToken::find_token(token).await? else {
            return Ok(None);
        };

        if token
            .expires_at
            .is_some_and(|expires_at| expires_at <= laravel::now().timestamp())
        {
            return Ok(None);
        }

        laravel::model::update!(token {
            last_used_at: laravel::now()
        })
        .await?;

        User::find(token.user_id).await
    }
}
