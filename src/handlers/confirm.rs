use laravel::config::Section;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;

use super::{intended, no_content};
use crate::config::AuthSettings;
use crate::screen::{self, Screen};

/// `ConfirmsPasswords::rules`: `required|current_password:web`.
#[laravel::input]
#[validate(authenticated)]
pub struct Confirm {
    #[validate(required, current_password)]
    password: Password,
}

/// `ConfirmsPasswords::showConfirmForm`.
pub async fn show_confirm(session: Session, settings: Section<AuthSettings>) -> View {
    Screen::new("csgt-confirm-password", screen::CONFIRM)
        .link("forgot-url", screen::FORGOT, settings.reset)
        .render(&session, &settings)
}

/// `ConfirmsPasswords::confirm`.
pub async fn confirm(session: Session, settings: Section<AuthSettings>, form: ValidRequest<Confirm>) -> Response {
    session.put("auth.password_confirmed_at", laravel::now().timestamp().as_second());

    if form.request().wants_json() {
        no_content()
    } else {
        intended(&session, &settings).into_response()
    }
}
