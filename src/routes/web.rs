use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{notes, registrations, sessions};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/notes");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        resource!(notes);
        resource!(notes::attachments::{store, show, destroy}).scope_bindings();
    });

    route.fallback(async || laravel::abort(404));
}
