use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
// @chisel-passkeys
use laravel_passkeys::Passkeys;
// @end-chisel-passkeys

use crate::http::middleware::{HandleInertiaRequests, handle_appearance};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        // @chisel-passkeys
        .with_providers(|providers| {
            // The routes are in src/routes/web.rs, where managing passkeys asks for the password.
            providers.add(Passkeys::<User>::new().redirect("/dashboard").ignore_routes());
        })
        // @end-chisel-passkeys
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // The frontend reads and writes this cookie itself.
            middleware.replace(EncryptCookies::except(["appearance"]));

            middleware.web(|web| {
                web.append(handle_appearance)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
