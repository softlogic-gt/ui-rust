use laravel::auth::{Authenticated, EmailVerification, MustVerifyEmail};
use laravel::config::Section;
use laravel::mail::Address;
use laravel::prelude::*;

use super::no_content;
use crate::config::AuthSettings;
use crate::messages::Messages;
use crate::screen::{self, Screen};

/// `VerifiesEmails::show`: the notice, or home for a user who already verified.
pub async fn notice<U: MustVerifyEmail>(
    user: Authenticated<U>,
    session: Session,
    settings: Section<AuthSettings>,
) -> Response {
    if user.has_verified_email() {
        return Redirect::to(settings.home.clone()).into_response();
    }

    Screen::new("csgt-verify-email", screen::RESEND)
        .render(&session, &settings)
        .into_response()
}

/// `VerifiesEmails::resend`.
pub async fn resend<U>(
    user: Authenticated<U>,
    verification: EmailVerification<U>,
    settings: Section<AuthSettings>,
    request: Request,
) -> laravel::Result<Response>
where
    U: MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    let json = request.wants_json();
    if user.has_verified_email() {
        return Ok(if json {
            no_content()
        } else {
            Redirect::to(settings.home.clone()).into_response()
        });
    }

    verification.send_link(&user).await?;

    Ok(if json {
        StatusCode::ACCEPTED.into_response()
    } else {
        Redirect::back()
            .with("status", Messages::of(&settings.locale).verification_sent)
            .into_response()
    })
}

/// `VerifiesEmails::verify`: the framework checks the signature, the user and the address.
pub async fn verify<U: MustVerifyEmail>(
    verification: EmailVerification<U>,
    settings: Section<AuthSettings>,
    request: Request,
) -> laravel::Result<Response> {
    verification.verify().await?;

    Ok(if request.wants_json() {
        no_content()
    } else {
        Redirect::to(settings.home.clone())
            .with("verified", true)
            .into_response()
    })
}
