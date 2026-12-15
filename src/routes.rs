use laravel::auth::{Authenticate, MustVerifyEmail, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::mail::Address;
use laravel::prelude::*;

use crate::config::AuthSettings;
use crate::handlers;
use crate::screen::{CONFIRM, EMAIL, FORGOT, LOGIN, LOGOUT, REGISTER, RESEND, RESET, UPDATE, VERIFY, VERIFY_NOTICE};

/// Adds the verification routes; stored by `with_verification`, where the user type is known to verify email.
pub type VerificationRoutes = fn(&mut Router, &AuthSettings);

/// `Auth::routes()` (`AuthRouteMethods`): the same URLs, methods and middleware.
pub fn mount<U>(route: &mut Router, settings: &AuthSettings, verification: Option<VerificationRoutes>)
where
    U: laravel::auth::Authenticatable,
    for<'a> &'a U: Into<Address>,
{
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get(LOGIN, handlers::show_login);
        route.post(LOGIN, handlers::login::<U>);
        if settings.register {
            route.get(REGISTER, handlers::show_register);
            if verification.is_none() {
                route.post(REGISTER, handlers::register::<U>);
            }
        }
    });

    route.middleware(Authenticate).group(|route| {
        route.post(LOGOUT, handlers::logout::<U>);
        if settings.confirm {
            route.get(CONFIRM, handlers::show_confirm);
            route.post(CONFIRM, handlers::confirm);
        }
    });

    // PHP puts no middleware on the reset screens: a logged-in user may reset a password too.
    if settings.reset {
        route.get(FORGOT, handlers::show_forgot_password);
        route.post(EMAIL, handlers::send_reset_link::<U>);
        route.get(RESET, handlers::show_reset_password);
        route.post(UPDATE, handlers::reset_password::<U>);
    }

    if let Some(verification) = verification {
        verification(route, settings);
    }
}

/// The routes `Auth::routes(['verify' => true])` adds, and the registration that sends the link.
pub fn verification<U>(route: &mut Router, settings: &AuthSettings)
where
    U: MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    if settings.register {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.post(REGISTER, handlers::register_and_verify::<U>);
        });
    }

    route.middleware(Authenticate).group(|route| {
        route.get(VERIFY_NOTICE, handlers::notice::<U>);
        route
            .post(RESEND, handlers::resend::<U>)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get(VERIFY, handlers::verify::<U>)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });
}
