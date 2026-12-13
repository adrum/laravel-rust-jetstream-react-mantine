use app::models::User;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_without_a_photo_get_an_avatar_of_their_initials(_app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Taylor Otwell" }).await?;

    assert_eq!(
        user.profile_photo_url().await?,
        "https://ui-avatars.com/api/?name=T%20O&color=7F9CF5&background=EBF4FF"
    );

    Ok(())
}

#[laravel::test]
async fn profile_photos_can_be_uploaded_and_deleted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.put("/user/profile-information")
        .acting_as(&user)
        .from("/user/profile")
        .attach("photo", Attachment::fake_image("photo.png", 64, 64))
        .form([("name", user.name.as_str()), ("email", user.email.as_str())])
        .await
        .assert_redirect_back_without_errors();

    let mut user = User::find_or_fail(user.id).await?;
    let path = user.profile_photo_path.clone().expect("the photo was stored");
    disk.assert_exists(&path).await;
    assert!(user.profile_photo_url().await?.ends_with(&path));

    user.delete_profile_photo().await?;

    disk.assert_missing(&path).await;
    assert!(User::find_or_fail(user.id).await?.profile_photo_path.is_none());

    Ok(())
}
