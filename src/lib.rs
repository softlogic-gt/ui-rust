//! Login, registration, password reset, email verification and password confirmation screens for CSGT apps.
//!
//! The framework does the authentication; this package supplies the routes, the handlers and the view that mount
//! the Vue screens of `@csgt/sidebar` (`<csgt-login>` and the others). See `docs/usage.md` for what an
//! application adds.

mod active;
mod config;
mod events;
mod handlers;
mod messages;
mod routes;
mod screen;

use std::marker::PhantomData;

use laravel::auth::{__PageKind, AuthConfig, Authenticatable, MustVerifyEmail};
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::mail::Address;

pub use self::config::AuthSettings;
pub use self::events::Registered;
pub use self::messages::Messages;

const LOCATION: &str = "csgt-auth";

/// Registers the package in an application: `providers.add(csgt_auth::AuthServiceProvider::<User>::new())`.
///
/// `U` is the application's user type, the one its session guard logs in.
pub struct AuthServiceProvider<U> {
    verification: Option<routes::VerificationRoutes>,
    user: PhantomData<fn() -> U>,
}

impl<U> AuthServiceProvider<U>
where
    U: Authenticatable,
    for<'a> &'a U: Into<Address>,
{
    /// The auth screens for users who do not verify their email.
    pub fn new() -> Self {
        Self {
            verification: None,
            user: PhantomData,
        }
    }
}

impl<U> AuthServiceProvider<U>
where
    U: MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    /// Adds the verification notice, resend and verify routes, and sends the link when a user registers.
    #[must_use]
    pub fn with_verification(mut self) -> Self {
        self.verification = Some(routes::verification::<U>);
        self
    }
}

impl<U> Default for AuthServiceProvider<U>
where
    U: Authenticatable,
    for<'a> &'a U: Into<Address>,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<U> ServiceProvider for AuthServiceProvider<U>
where
    U: Authenticatable,
    for<'a> &'a U: Into<Address>,
{
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        let settings = app.config().section::<AuthSettings>().clone();
        let verification = self.verification;

        app.views().namespace("csgt_auth", laravel::embed!("resources/views"));
        app.routing()
            .web(move |route| routes::mount::<U>(route, &settings, verification));
    }
}

/// Marks the login page and, when `AUTH_RESET` is on, the reset page, so guests are sent to the login screen and
/// reset links open the reset screen. Call it in the application's `with_auth`, next to the session guard.
pub fn pages(auth: &mut AuthConfig, config: &Config) {
    auth.__page(__PageKind::Login, handlers::show_login, LOCATION);
    if config.section::<AuthSettings>().reset {
        auth.__page(__PageKind::ResetPassword, handlers::show_reset_password, LOCATION);
    }
}

/// Marks the verification notice and verify pages. Required when the user type derives `MustVerifyEmail`, and
/// only then: the framework refuses to serve requests otherwise.
pub fn verification_pages<U: MustVerifyEmail>(auth: &mut AuthConfig) {
    auth.__page(__PageKind::VerificationNotice, handlers::notice::<U>, LOCATION);
    auth.__page(__PageKind::VerifyEmail, handlers::verify::<U>, LOCATION);
}
