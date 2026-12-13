use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_passkeys::Passkey;
use laravel_passkeys::webauthn::StoredCredential;

fn confirmed() -> serde_json::Value {
    json!({ "auth": { "password_confirmed_at": laravel::now().timestamp().as_second() } })
}

async fn passkey_for(user: &User) -> laravel::Result<Passkey> {
    let credential = StoredCredential {
        public_key: String::new(),
        algorithm: -7,
        counter: 0,
        aaguid: "00000000-0000-0000-0000-000000000000".to_owned(),
        user_handle: String::new(),
        transports: Vec::new(),
        backup_eligible: false,
        backed_up: false,
    };

    create!(Passkey {
        user_id: user.id,
        name: "MacBook Pro",
        credential_id: "credential-id",
        credential,
    })
    .await
}

#[laravel::test]
async fn the_profile_page_shares_passkey_state(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile/Show")
        .equals("canManagePasskeys", true)
        .has_count("passkeys", 0);

    Ok(())
}

#[laravel::test]
async fn the_profile_page_lists_the_users_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    passkey_for(&user).await?;

    app.get("/user/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("passkeys", 1)
        .equals("passkeys.0.name", "MacBook Pro");

    Ok(())
}

#[laravel::test]
async fn passkeys_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let passkey = passkey_for(&user).await?;

    app.delete(format!("/user/passkeys/{}", passkey.id))
        .acting_as(&user)
        .with_session(confirmed())
        .from("/user/profile")
        .await
        .assert_redirect_back_without_errors();

    assert!(Passkey::find(passkey.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn passkey_management_requires_a_confirmed_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/passkeys/options")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn passkeys_are_deleted_with_the_user(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let passkey = passkey_for(&user).await?;

    user.delete().await?;

    assert!(Passkey::find(passkey.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn guests_can_ask_for_passkey_login_options(app: Application) {
    app.get("/passkeys/login/options")
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_json_matches(|json| json.has("options"));
}
