use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn other_browser_sessions_can_be_logged_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/user/other-browser-sessions")
        .acting_as(&user)
        .from("/user/profile")
        .form([("password", "password")])
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn the_password_must_be_correct_to_log_out_other_sessions(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/user/other-browser-sessions")
        .acting_as(&user)
        .from("/user/profile")
        .form([("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    Ok(())
}

fn database_sessions() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

#[laravel::test(app = database_sessions)]
async fn the_profile_lists_the_users_sessions_and_logging_out_removes_the_others(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let login = || {
        app.post("/login")
            .header(
                "User-Agent",
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15",
            )
            .form([("email", user.email.as_str()), ("password", "password")])
    };

    let other = login().await;
    let current = login().await;

    app.get("/user/profile")
        .with_cookies_from(&current)
        .await
        .assert_inertia()
        .has_count("sessions", 2)
        .equals("sessions.0.agent.platform", "OS X")
        .equals("sessions.0.agent.browser", "Safari")
        .equals("sessions.0.agent.is_desktop", true)
        .satisfies("sessions", |sessions: Vec<serde_json::Value>| {
            sessions
                .iter()
                .filter(|session| session["is_current_device"] == true)
                .count()
                == 1
        });

    let logout = app
        .delete("/user/other-browser-sessions")
        .with_cookies_from(&current)
        .form([("password", "password")])
        .await;
    logout.assert_redirect();

    app.get("/dashboard")
        .with_cookies_from(&other)
        .await
        .assert_redirect_to("/login");

    app.get("/user/profile")
        .with_cookies_from(&current)
        .with_cookies_from(&logout)
        .await
        .assert_inertia()
        .has_count("sessions", 1)
        .equals("sessions.0.is_current_device", true);

    Ok(())
}
