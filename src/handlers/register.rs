use laravel::auth::{Auth, Authenticatable, EmailVerification, MustVerifyEmail};
use laravel::config::Section;
use laravel::db;
use laravel::hash::{self, Password};
use laravel::mail::Address;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;
use serde_json::json;

use crate::config::AuthSettings;
use crate::events::Registered;
use crate::screen::{self, Screen};

/// The `RegisterController` stub's rules: `name` required, at most 255; `email` required, valid, at most 255 and
/// unique in `users`; `password` at least 8 characters and confirmed.
#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique("users", "email"))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// `RegistersUsers::showRegistrationForm`.
pub async fn show_register(session: Session, settings: Section<AuthSettings>) -> View {
    Screen::new("csgt-register", screen::REGISTER)
        .link("login-url", screen::LOGIN, true)
        .old(&["name", "email"])
        .render(&session, &settings)
}

/// `RegistersUsers::register`: creates the user (the `RegisterController` stub's `create`) and logs them in.
pub async fn register<U: Authenticatable>(
    auth: Auth<U>,
    settings: Section<AuthSettings>,
    form: ValidRequest<Register>,
) -> laravel::Result<Response> {
    create_and_log_in(&auth, &form).await?;

    Ok(registered(&form, &settings))
}

/// `register` for users who verify their email: the `Registered` event's listener sends the link.
pub async fn register_and_verify<U>(
    auth: Auth<U>,
    verification: EmailVerification<U>,
    settings: Section<AuthSettings>,
    form: ValidRequest<Register>,
) -> laravel::Result<Response>
where
    U: MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    let user = create_and_log_in(&auth, &form).await?;
    verification.send_link(&user).await?;

    Ok(registered(&form, &settings))
}

/// Inserts the user (the table is the application's `users`; the package does not know its model), then loads
/// them through the guard's provider and logs them in.
async fn create_and_log_in<U: Authenticatable>(auth: &Auth<U>, form: &Register) -> laravel::Result<U> {
    let (name, email) = (&form.name, &form.email);
    let hashed = hash::make(&form.password).await?;
    let now = laravel::now().timestamp();

    // The insert and the `Registered` listeners share one transaction: a listener that fails rolls the user back.
    db::transaction(async |_| {
        let id = db::query!(
            "INSERT INTO users (name, email, password, created_at, updated_at) VALUES ({name}, {email}, {hashed}, {now}, {now})"
        )
        .insert()
        .await?
        .last_insert_id()?
        .and_then(|id| u64::try_from(id).ok())
        .ok_or_else(|| laravel::Error::msg("the database did not return the new user's id"))?;

        Registered {
            user_id: id,
            email: email.clone(),
        }
        .dispatch()
        .await
    })
    .await?;

    let user = auth
        .validate(email, &form.password)
        .await?
        .ok_or_else(|| laravel::Error::msg("the user that registration just created can't be found"))?;
    auth.login(&user).await?;

    Ok(user)
}

fn registered(form: &ValidRequest<Register>, settings: &AuthSettings) -> Response {
    if form.request().wants_json() {
        return (StatusCode::CREATED, Json(json!([]))).into_response();
    }

    Redirect::to(settings.home.clone()).into_response()
}
