use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::auth::{login, profile, register, update};

pub fn routes(route: &mut Router) {
    // Public auth routes (registration & login). CSRF is skipped so JSON/API
    // clients can call these without first fetching an XSRF token.
    route.without_middleware::<PreventRequestForgery>().group(|route| {
        route.post("/register", register::register);
        route.post("/login", login::login);
    });

    // Protected auth routes (require a signed-in session).
    route
        .middleware(Authenticate)
        .without_middleware::<PreventRequestForgery>()
        .group(|route| {
            route.get("/profile", profile::show);
            route.put("/profile", update::update);
        });

    route.fallback(async || laravel::abort(404));
}
