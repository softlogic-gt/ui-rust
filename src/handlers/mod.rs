//! The handlers the package routes. Each ports a method of `ui`'s auth traits; see docs/parity.md.

mod confirm;
mod login;
mod passwords;
mod register;
mod verification;

pub use self::confirm::{confirm, show_confirm};
pub use self::login::{login, logout, show_login};
pub use self::passwords::{reset_password, send_reset_link, show_forgot_password, show_reset_password};
pub use self::register::{register, register_and_verify, show_register};
pub use self::verification::{notice, resend, verify};

use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::config::AuthSettings;

/// A form field's error for a JSON client: `{"message": .., "errors": {field: [..]}}` with `status`.
pub(crate) fn json_error(status: StatusCode, field: &str, message: &str) -> Response {
    (
        status,
        Json(json!({ "message": message, "errors": { field: [message] } })),
    )
        .into_response()
}

/// A validation error on one field: the browser goes back to the form, a JSON client gets a `422`.
pub(crate) fn invalid(field: &str, message: &str) -> laravel::Error {
    InvalidInput::new().with(field, message).into()
}

/// Where to send the user when no page was intended: the page the guest tried to visit, else `AUTH_HOME`.
pub(crate) fn intended(session: &Session, settings: &AuthSettings) -> Redirect {
    // The key `Redirect::intended` pulls (laravel-rust-http `auth/mod.rs`, `INTENDED`); it takes a route handler as the fallback, and `AUTH_HOME` is a path.
    Redirect::to(
        session
            .pull::<String>("url.intended")
            .unwrap_or_else(|| settings.home.clone()),
    )
}

pub(crate) fn no_content() -> Response {
    StatusCode::NO_CONTENT.into_response()
}
