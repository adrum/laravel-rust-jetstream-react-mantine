use laravel::db::Json as JsonColumn;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::jetstream;
use crate::models::{PersonalAccessToken, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateApiToken {
    #[validate(required, max_length(255))]
    name: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateApiToken {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Serialize)]
struct TokenSummary {
    #[serde(flatten)]
    token: PersonalAccessToken,
    last_used_ago: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tokens: Vec<TokenSummary> = tokens_of(&user)
        .get()
        .await?
        .into_iter()
        .map(|token| TokenSummary {
            last_used_ago: token.last_used_at.map(|used_at| used_at.for_humans()),
            token,
        })
        .collect();

    Ok(inertia::render(
        "API/Index",
        props! {
            tokens => tokens,
            availablePermissions => jetstream::PERMISSIONS,
            defaultPermissions => jetstream::DEFAULT_PERMISSIONS,
        },
    ))
}

/// Creates a token, and shows its plain text once.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateApiToken>,
) -> laravel::Result<Redirect> {
    let (_, plain_text) =
        PersonalAccessToken::issue(&user, &form.name, jetstream::valid_permissions(&form.permissions)).await?;

    let (_, secret) = plain_text.split_once('|').unwrap_or_default();

    Ok(Redirect::back().with("flash", json!({ "token": secret })))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<UpdateApiToken>,
) -> laravel::Result<Redirect> {
    let mut token = tokens_of(&user)
        .filter(PersonalAccessToken::id.eq(id))
        .first_or_fail()
        .await?;

    update!(token {
        abilities: JsonColumn(jetstream::valid_permissions(&form.permissions))
    })
    .await?;

    Ok(Redirect::back().status(303))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    tokens_of(&user).filter(PersonalAccessToken::id.eq(id)).delete().await?;

    Ok(Redirect::back().status(303))
}

fn tokens_of(user: &User) -> laravel::db::Builder<PersonalAccessToken> {
    PersonalAccessToken::query().filter(PersonalAccessToken::user_id.eq(user.id))
}
