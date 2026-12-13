use app::models::{PersonalAccessToken, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn api_token_permissions_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (token, _) =
        PersonalAccessToken::issue(&user, "Test Token", vec!["create".to_owned(), "read".to_owned()]).await?;

    app.put(format!("/user/api-tokens/{}", token.id))
        .acting_as(&user)
        .json(json!({ "permissions": ["delete", "missing-permission"] }))
        .await;

    let token = PersonalAccessToken::find_or_fail(token.id).await?;

    assert!(token.can("delete"));
    assert!(!token.can("read"));
    assert!(!token.can("missing-permission"));

    Ok(())
}

#[laravel::test]
async fn users_cant_update_other_users_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (token, _) = PersonalAccessToken::issue(&other, "Test Token", vec!["read".to_owned()]).await?;

    app.put(format!("/user/api-tokens/{}", token.id))
        .acting_as(&user)
        .json(json!({ "permissions": ["delete"] }))
        .await
        .assert_status(404);

    Ok(())
}
