use laravel::db::Json;
use laravel::model::{BelongsTo, create, model};
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::User;

/// An API token. Only a hash of the token is stored, so the plain text is shown to the user once,
/// when it's created.
#[model]
pub struct PersonalAccessToken {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub abilities: Json<Vec<String>>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl PersonalAccessToken {
    /// Creates a token for the user, and returns it with the plain text the client sends as
    /// `Authorization: Bearer {id}|{secret}`.
    pub async fn issue(user: &User, name: &str, abilities: Vec<String>) -> laravel::Result<(Self, String)> {
        let secret = str::random(40);

        let token = create!(PersonalAccessToken {
            user_id: user.id,
            name,
            token: hash(&secret),
            abilities: Json(abilities),
        })
        .await?;

        let plain_text = format!("{}|{secret}", token.id);

        Ok((token, plain_text))
    }

    /// Finds the token that a bearer token's plain text names, if its secret matches.
    pub async fn find_token(plain_text: &str) -> laravel::Result<Option<Self>> {
        let Some((id, secret)) = plain_text.split_once('|') else {
            return Self::first_where(Self::token.eq(hash(plain_text))).await;
        };

        let Ok(id) = id.parse::<i64>() else {
            return Ok(None);
        };

        Ok(Self::find(id).await?.filter(|token| token.token == hash(secret)))
    }

    /// Whether the token may perform the ability, where `*` grants every ability.
    pub fn can(&self, ability: &str) -> bool {
        self.abilities
            .iter()
            .any(|granted| granted == "*" || granted == ability)
    }
}

fn hash(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}
