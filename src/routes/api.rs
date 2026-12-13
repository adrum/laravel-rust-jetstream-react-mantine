// @chisel-api
use laravel::auth::Authenticate;
// @end-chisel-api
use laravel::prelude::*;
use serde_json::json;

// @chisel-api
use crate::http::guards::ApiTokens;
use crate::models::User;
// @end-chisel-api

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // @chisel-api
    route
        .get("/user", async |Authenticated(user): Authenticated<User>| Json(user))
        .middleware(Authenticate::via::<ApiTokens>());
    // @end-chisel-api

    route.fallback(async || laravel::abort(404));
}
