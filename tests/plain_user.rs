//! A user type that does not verify email: no verification routes, no link on register.

use csgt_auth::AuthServiceProvider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Users, create, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

laravel::db::migrations!(fn app_migrations = "tests/database/migrations");

#[model(table = "users")]
#[derive(Authenticatable)]
pub struct Member {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<&Member> for Address {
    fn from(member: &Member) -> Self {
        Address::new(&member.email).with_name(&member.name)
    }
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("BCRYPT_ROUNDS", "4"),
            ("AUTH_LAYOUT", "testapp::layouts.app"),
            ("CACHE_STORE", "memory"),
        ])
        .with_providers(|providers| {
            providers.add(AuthServiceProvider::<Member>::new());
        })
        .with_migrations(app_migrations())
        .with_auth(|auth, config| {
            auth.session::<Users<Member>>();
            csgt_auth::pages(auth, config);
        })
        .with_views(|views, _| {
            views.namespace("testapp", "tests/views");
        })
        .refresh_database()
}

fn create_app() -> Application {
    configure().create()
}

#[laravel::test(app = create_app)]
async fn without_verification_there_are_no_verification_routes_and_registering_just_logs_in(
    app: Application,
) -> laravel::Result<()> {
    app.get("/email/verify").await.assert_not_found();
    app.post("/email/resend").await.assert_not_found();

    app.post("/register")
        .form([
            ("name", "N"),
            ("email", "n@example.com"),
            ("password", "long enough pw"),
            ("password_confirmation", "long enough pw"),
        ])
        .await
        .assert_redirect_to("/home")
        .assert_authenticated();

    let member = create!(Member {
        name: "A",
        email: "a@example.com",
        password: "password"
    })
    .await?;
    app.post("/login")
        .json(json!({"email": member.email, "password": "password"}))
        .await
        .assert_no_content();

    Ok(())
}
