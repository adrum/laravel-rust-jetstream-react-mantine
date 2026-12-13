use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("canLogin", true)
        // @chisel-registration
        .equals("canRegister", true)
        // @end-chisel-registration
        .equals("laravelVersion", laravel::VERSION);
}
