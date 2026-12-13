use app::models::{PersonalAccessToken, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn api_tokens_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (token, _) =
        PersonalAccessToken::issue(&user, "Test Token", vec!["create".to_owned(), "read".to_owned()]).await?;

    app.delete(format!("/user/api-tokens/{}", token.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert!(PersonalAccessToken::find(token.id).await?.is_none());

    Ok(())
}
