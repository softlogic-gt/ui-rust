mod common;

use laravel::testing::prelude::*;
use serde_json::json;

fn with_tagline() -> Application {
    common::configure().with_env("AUTH_TAGLINE", "Work, together").create()
}

#[laravel::test(app = with_tagline)]
async fn the_tagline_reaches_the_screen(app: Application) {
    let (_, props) = common::screen(&app.get("/login").await);

    assert_eq!(props["tagline"], "Work, together");
}

#[laravel::test(app = common::create)]
async fn there_is_no_tagline_unless_configured(app: Application) {
    let (_, props) = common::screen(&app.get("/login").await);

    assert!(props.get("tagline").is_none());
}

fn english() -> Application {
    common::configure().with_env("AUTH_LOCALE", "en").create()
}

#[laravel::test(app = english)]
async fn english_is_the_other_language_of_the_texts(app: Application) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;

    app.post("/login")
        .json(json!({"email": "ana@example.com", "password": "wrong"}))
        .await
        .assert_json_path("errors.email.0", "These credentials do not match our records.");
    app.post("/password/email")
        .json(json!({"email": "ana@example.com"}))
        .await
        .assert_json_path("message", "We have emailed your password reset link.");

    Ok(())
}

fn another_home() -> Application {
    common::configure().with_env("AUTH_HOME", "/dashboard").create()
}

#[laravel::test(app = another_home)]
async fn the_home_path_is_configurable(app: Application) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;

    app.post("/login")
        .form([("email", "ana@example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

fn another_limit() -> Application {
    common::configure()
        .with_envs([("AUTH_MAX_ATTEMPTS", "2"), ("AUTH_DECAY_MINUTES", "10")])
        .create()
}

#[laravel::test(app = another_limit)]
async fn the_lockout_limits_are_configurable(app: Application) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;
    let attempt = || {
        app.post("/login")
            .json(json!({"email": "ana@example.com", "password": "wrong"}))
    };

    attempt().await.assert_status(422);
    attempt().await.assert_status(422);
    let locked = attempt().await;
    locked.assert_status(429);
    assert!(
        locked.json()["message"]
            .as_str()
            .is_some_and(|message| message.contains("segundos"))
    );

    Ok(())
}

fn without_reset_and_confirmation() -> Application {
    common::configure()
        .with_envs([("AUTH_RESET", "false"), ("AUTH_CONFIRM", "false")])
        .create()
}

#[laravel::test(app = without_reset_and_confirmation)]
async fn reset_and_confirmation_can_be_turned_off(app: Application) {
    for uri in ["/password/reset", "/password/reset/x", "/password/confirm"] {
        app.get(uri).await.assert_not_found();
    }
    app.post("/password/email").await.assert_not_found();
    app.post("/password/reset").await.assert_not_found();

    let (_, props) = common::screen(&app.get("/login").await);
    assert!(props.get("forgot-url").is_none());
    assert!(props.get("register-url").is_some());
}

#[laravel::test(app = common::create)]
async fn values_with_vue_delimiters_come_back_unchanged_on_every_form(app: Application) {
    let typed = "{{ constructor.constructor('alert(1)')() }}";

    let register = app
        .post("/register")
        .from("/register")
        .form([
            ("name", typed),
            ("email", typed),
            ("password", "x"),
            ("password_confirmation", "y"),
        ])
        .await;
    let (_, props) = common::screen(&app.get("/register").with_cookies_from(&register).await);
    assert_eq!(props["old"], json!({"name": typed, "email": typed}));

    let forgot = app
        .post("/password/email")
        .from("/password/reset")
        .form([("email", typed)])
        .await;
    let (_, props) = common::screen(&app.get("/password/reset").with_cookies_from(&forgot).await);
    assert_eq!(props["old"]["email"], typed);

    let encoded: String = typed
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect();
    let reset = app.get(format!("/password/reset/x?email={encoded}")).await;
    let (_, props) = common::screen(&reset);
    assert_eq!(props["email"], typed);
}
