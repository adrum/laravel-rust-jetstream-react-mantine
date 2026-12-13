// @chisel-api
use app::models::{PersonalAccessToken, User};
// @end-chisel-api
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

// @chisel-api
#[laravel::test]
async fn api_tokens_authenticate_api_requests(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (token, plain_text) = PersonalAccessToken::issue(&user, "Test Token", vec!["read".to_owned()]).await?;

    app.get("/api/user")
        .header("Authorization", format!("Bearer {plain_text}"))
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str());

    let (_, secret) = plain_text.split_once('|').expect("the token has an ID");

    app.get("/api/user")
        .header("Authorization", format!("Bearer {secret}"))
        .header("Accept", "application/json")
        .await
        .assert_ok();

    let token = PersonalAccessToken::find_or_fail(token.id).await?;
    assert!(token.last_used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn api_requests_without_a_valid_token_are_rejected(app: Application) {
    app.get("/api/user")
        .header("Accept", "application/json")
        .await
        .assert_status(401);

    app.get("/api/user")
        .header("Authorization", "Bearer 1|not-a-real-token")
        .header("Accept", "application/json")
        .await
        .assert_status(401);
}
// @end-chisel-api
