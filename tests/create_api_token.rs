use app::models::{PersonalAccessToken, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_tokens_page_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    PersonalAccessToken::issue(&user, "Test Token", vec!["read".to_owned()]).await?;

    app.get("/user/api-tokens")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("API/Index")
        .has_count("tokens", 1)
        .equals("tokens.0.name", "Test Token")
        .missing("tokens.0.token")
        .equals("availablePermissions", json!(["create", "delete", "read", "update"]))
        .equals("defaultPermissions", json!(["read"]));

    Ok(())
}

#[laravel::test]
async fn api_tokens_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/api-tokens")
        .acting_as(&user)
        .json(json!({ "name": "Test Token", "permissions": ["read", "update", "missing"] }))
        .await;

    let tokens = PersonalAccessToken::query()
        .filter(PersonalAccessToken::user_id.eq(user.id))
        .get()
        .await?;

    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].name, "Test Token");
    assert!(tokens[0].can("read"));
    assert!(!tokens[0].can("delete"));
    assert!(!tokens[0].can("missing"));

    Ok(())
}

#[laravel::test]
async fn the_new_token_is_flashed_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/api-tokens")
        .acting_as(&user)
        .from("/user/api-tokens")
        .form([("name", "Test Token")])
        .await
        .assert_redirect_to("/user/api-tokens")
        .assert_session_where("flash.token", |token: String| token.len() == 40);

    Ok(())
}
