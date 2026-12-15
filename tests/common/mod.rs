#![allow(dead_code)]

use std::path::PathBuf;

use csgt_auth::AuthServiceProvider;
use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Users, create, model};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

laravel::db::migrations!(fn app_migrations = "tests/database/migrations");

/// The application's own user model; the package never defines it.
#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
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

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// An application with this package installed, a `users` table and a session guard, on a fresh MySQL database.
/// The texts are Spanish, as in the PHP fixtures.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("BCRYPT_ROUNDS", "4"),
            ("AUTH_LOCALE", "es"),
            ("AUTH_LAYOUT", "testapp::layouts.app"),
            ("CACHE_STORE", "memory"),
        ])
        .with_providers(|providers| {
            providers.add(AuthServiceProvider::<User>::new().with_verification());
        })
        .with_migrations(app_migrations())
        .with_auth(|auth, config| {
            auth.session::<Users<User>>();
            csgt_auth::pages(auth, config);
            csgt_auth::verification_pages::<User>(auth);
        })
        .with_views(|views, _| {
            views.namespace("testapp", "tests/views");
        })
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

/// A verified, active user with the password `password`.
pub async fn make_user(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Test User",
        email,
        email_verified_at: laravel::now(),
        password: "password"
    })
    .await
}

/// A user whose bcrypt hash was made by PHP (a `$2y$` string), with the given password.
pub async fn make_user_with_hash(email: &str, hash: &str) -> laravel::Result<()> {
    laravel::db::query!(
        "INSERT INTO users (name, email, email_verified_at, password, created_at, updated_at) VALUES ('PHP User', {email}, NOW(), {hash}, NOW(), NOW())"
    )
    .insert()
    .await?;

    Ok(())
}

pub async fn deactivate(email: &str) -> laravel::Result<()> {
    laravel::db::query!("UPDATE users SET active = 0 WHERE email = {email}")
        .update()
        .await?;

    Ok(())
}

/// The `output` that `parity/run.sh` recorded from the PHP package for this case.
pub fn fixture(case: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("parity/fixtures/{case}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("missing fixture {}: {error}. Run parity/run.sh", path.display()));
    let mut fixture: Value = serde_json::from_str(&text).expect("fixture is valid JSON");

    fixture["output"].take()
}

/// The Vue component a page mounts and its props: `<csgt-login v-bind='{...}'>`.
pub fn screen(response: &TestResponse) -> (String, Value) {
    let html = response.text();
    let bind_at = html
        .find("v-bind='")
        .unwrap_or_else(|| panic!("no auth component in the page:\n{html}"));
    let tag_at = html[..bind_at]
        .rfind("<csgt-")
        .expect("the props belong to a component");
    let tag = html[tag_at + 1..]
        .split_whitespace()
        .next()
        .expect("a tag name")
        .to_owned();
    let json = &html[bind_at + "v-bind='".len()..];
    let json = &json[..json.find('\'').expect("the props attribute closes")];

    (tag, serde_json::from_str(json).expect("the props are JSON"))
}

/// A fixture's props without what the Rust side leaves out on purpose: the CSRF token, `_token` and the empty-vs-object difference.
pub fn php_props(screen: &Value) -> Value {
    let mut props = screen["params"].clone();
    let object = props.as_object_mut().expect("params are an object");
    object.remove("csrf");
    for key in ["errors", "old"] {
        if object[key].as_array().is_some_and(Vec::is_empty) {
            object.insert(key.to_owned(), json!({}));
        }
    }
    if let Some(old) = object["old"].as_object_mut() {
        old.remove("_token");
        old.retain(|_, value| !value.is_null());
    }

    props
}

/// The props of a page without its CSRF token.
pub fn props_without_csrf(props: &Value) -> Value {
    let mut props = props.clone();
    props.as_object_mut().expect("props are an object").remove("csrf");

    props
}

pub fn with_host(path: &str) -> String {
    format!("http://localhost{path}")
}
