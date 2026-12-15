use laravel::auth::{Auth, Authenticatable, Passwords};
use laravel::config::Section;
use laravel::hash::Password;
use laravel::mail::Address;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};
use laravel::view::View;
use serde_json::json;

use super::invalid;
use crate::active::is_active;
use crate::config::AuthSettings;
use crate::messages::Messages;
use crate::screen::{self, Screen};

#[laravel::input]
#[validate(anyone)]
pub struct Forgot {
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetForm {
    #[validate(required)]
    token: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

/// `SendsPasswordResetEmails::showLinkRequestForm`.
pub async fn show_forgot_password(session: Session, settings: Section<AuthSettings>) -> View {
    Screen::new("csgt-forgot-password", screen::EMAIL)
        .link("login-url", screen::LOGIN, true)
        .old(&["email"])
        .render(&session, &settings)
}

/// `SendsPasswordResetEmails::sendResetLinkEmail`. An unknown address gets the same answer as a known one,
/// where PHP said it was not found.
pub async fn send_reset_link<U>(
    passwords: Passwords<U>,
    settings: Section<AuthSettings>,
    form: ValidRequest<Forgot>,
) -> laravel::Result<Response>
where
    U: Authenticatable,
    for<'a> &'a U: Into<Address>,
{
    passwords.send_reset_link(&form.email).await?;
    let message = Messages::of(&settings.locale).reset_link_sent;

    Ok(if form.request().wants_json() {
        Json(json!({ "message": message })).into_response()
    } else {
        Redirect::back().with("status", message).into_response()
    })
}

/// `ResetsPasswords::showResetForm`.
pub async fn show_reset_password(
    session: Session,
    settings: Section<AuthSettings>,
    Params(token): Params<String>,
    Query(link): Query<ResetLink>,
) -> View {
    let email = Some(link.email)
        .filter(|email| !email.is_empty())
        .or_else(|| session.old("email"));

    Screen::new("csgt-reset-password", screen::UPDATE)
        .prop("token", Some(token))
        .prop("email", email)
        .old(&["email"])
        .render(&session, &settings)
}

/// `ResetsPasswords::reset`: stores the new password and logs the user in, unless they are inactive.
pub async fn reset_password<U>(
    passwords: Passwords<U>,
    auth: Auth<U>,
    settings: Section<AuthSettings>,
    form: ValidRequest<ResetForm>,
) -> laravel::Result<Response>
where
    U: Authenticatable,
{
    let messages = Messages::of(&settings.locale);
    let user = match passwords.reset(&form.email, &form.token, &form.password).await {
        Ok(user) => user,
        // The framework's message is English; PHP's is `passwords.token`.
        Err(error) if error.is::<InvalidInput>() => return Err(invalid("email", messages.invalid_token)),
        Err(error) => return Err(error),
    };

    let may_log_in = !settings.require_active || is_active(&user).await?;
    if may_log_in {
        auth.login(&user).await?;
    }

    if form.request().wants_json() {
        return Ok(Json(json!({ "message": messages.password_reset })).into_response());
    }
    let to = if may_log_in {
        settings.home.as_str()
    } else {
        screen::LOGIN
    };

    Ok(Redirect::to(to).with("status", messages.password_reset).into_response())
}
