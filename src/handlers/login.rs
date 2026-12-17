use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::view::View;

use super::{intended, invalid, json_error, no_content};
use crate::active::is_active;
use crate::config::AuthSettings;
use crate::messages::Messages;
use crate::screen::{self, Screen};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

/// `AuthenticatesUsers::showLoginForm`.
pub async fn show_login(session: Session, settings: Section<AuthSettings>) -> View {
    Screen::new("csgt-login", screen::LOGIN)
        .link("forgot-url", screen::FORGOT, settings.reset)
        .link("register-url", screen::REGISTER, settings.register)
        .old(&["email"])
        .render(&session, &settings)
}

/// `AuthenticatesUsers::login` with `ThrottlesLogins`. A wrong password, an unknown user and an inactive user
/// get the same answer and all count towards the lockout.
pub async fn login<U>(
    auth: Auth<U>,
    session: Session,
    settings: Section<AuthSettings>,
    form: ValidRequest<Login>,
) -> laravel::Result<Response>
where
    U: laravel::auth::Authenticatable,
{
    let messages = Messages::of(&settings.locale);
    let key = format!("login:{}|{}", form.email.to_lowercase(), form.request().ip());
    let limit = Limit::per(settings.max_attempts, i64::from(settings.decay_minutes).minutes());
    let json = form.request().wants_json();

    if let Err(locked) = rate_limit::check(&key, limit).await? {
        let message = messages.throttle_in(locked.retry_after().as_secs().max(1));
        if json {
            return Ok(json_error(StatusCode::TOO_MANY_REQUESTS, "email", &message)
                .with_header("retry-after", locked.retry_after().as_secs().max(1).to_string()));
        }

        return Err(invalid("email", &message));
    }

    let user = match auth.validate(&form.email, &form.password).await? {
        Some(user) if !settings.require_active || is_active(&user).await? => user,
        _ => {
            rate_limit::hit(&key, limit).await?;

            return Err(invalid("email", messages.failed));
        }
    };

    rate_limit::clear(&key).await?;
    auth.login(&user).remember(form.remember).await?;
    session.put("auth.password_confirmed_at", laravel::now().timestamp().as_second());

    Ok(if json {
        no_content()
    } else {
        intended(&session, &settings).into_response()
    })
}

/// `AuthenticatesUsers::logout`.
pub async fn logout<U>(auth: Auth<U>, request: Request) -> laravel::Result<Response>
where
    U: laravel::auth::Authenticatable,
{
    auth.logout().await?;

    Ok(if request.wants_json() {
        no_content()
    } else {
        Redirect::to("/").into_response()
    })
}
