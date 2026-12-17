mod common;

use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const GOOD: [(&str, &str); 4] = [
    ("name", "New User"),
    ("email", "new@example.com"),
    ("password", "long enough pw"),
    ("password_confirmation", "long enough pw"),
];

fn with(field: &str, value: &str) -> Vec<(String, String)> {
    GOOD.iter()
        .map(|&(name, old)| (name.to_owned(), if name == field { value } else { old }.to_owned()))
        .collect()
}

fn php() -> Value {
    common::fixture("register")
}

#[laravel::test(app = common::create)]
async fn the_register_screen_has_the_props_php_gives_it(app: Application) {
    let response = app.get("/register").await;
    let (component, props) = common::screen(&response);

    assert_eq!(component, "csgt-register");
    assert_eq!(common::props_without_csrf(&props), common::php_props(&php()["screen"]));
}

#[laravel::test(app = common::create)]
async fn the_fields_php_validates_are_validated(app: Application) -> laravel::Result<()> {
    common::make_user("taken@example.com").await?;
    let mut short = with("password", "short");
    short.retain(|(name, _)| name != "password_confirmation");
    short.push(("password_confirmation".to_owned(), "short".to_owned()));

    let cases = [
        ("empty", vec![], "name"),
        ("bad_email", with("email", "not-an-email"), "email"),
        ("taken_email", with("email", "taken@example.com"), "email"),
        ("short_password", short, "password"),
        (
            "password_not_confirmed",
            with("password_confirmation", "different"),
            "password",
        ),
        ("long_name", with("name", &"x".repeat(256)), "name"),
    ];

    for (case, form, field) in cases {
        let php_fields = php()[case]["body"]["errors"]
            .as_object()
            .expect("php's errors")
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        assert!(
            php_fields.iter().any(|name| name == field),
            "php reports {field} for {case}"
        );

        app.post("/register")
            .form(form.clone())
            .from("/register")
            .await
            .assert_redirect_back_with_errors(&[field]);
        app.post("/register")
            .json(form)
            .await
            .assert_status(422)
            .assert_invalid(&[field]);
    }

    app.post("/register")
        .json(json!({}))
        .await
        .assert_invalid(&["name", "email", "password"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_failed_registration_keeps_the_name_and_email_but_never_the_password(app: Application) {
    let response = app.post("/register").from("/register").form(with("email", "bad")).await;
    response
        .assert_redirect_to("/register")
        .assert_session_missing_input("password");

    let (_, props) = common::screen(&app.get("/register").with_cookies_from(&response).await);

    assert_eq!(
        props["errors"]
            .as_object()
            .map(|errors| errors.keys().cloned().collect::<Vec<_>>()),
        Some(vec!["email".to_owned()])
    );
    assert_eq!(
        common::props_without_csrf(&props)["old"],
        common::php_props(&php()["web_failure"])["old"]
    );
}

#[laravel::test(app = common::create)]
async fn registering_creates_a_user_with_a_bcrypt_hash_logs_in_and_sends_the_verification_link(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app.post("/register").form(GOOD).await;
    response.assert_redirect_to("/home").assert_authenticated();

    let row = laravel::db::query!(
        "SELECT name, password, email_verified_at IS NOT NULL AS verified FROM users WHERE email = 'new@example.com'"
    )
    .select_one()
    .await?
    .expect("the user exists");
    let stored: String = row.try_get("password")?;
    assert_eq!(row.try_get::<String>("name")?, "New User");
    assert!(stored.starts_with("$2y$"), "{stored}");
    assert_eq!(php()["created"]["hash_prefix"], "$2y$");
    assert_eq!(row.try_get::<bool>("verified")?, php()["created"]["verified"]);
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    // The password the user typed is the one stored.
    app.post("/logout").await.assert_guest();
    app.post("/login")
        .form([("email", "new@example.com"), ("password", "long enough pw")])
        .await
        .assert_authenticated();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn json_registration_returns_201(app: Application) {
    app.post("/register").json(json!({
        "name": "Json", "email": "json@example.com", "password": "long enough pw", "password_confirmation": "long enough pw"
    }))
    .await
    .assert_status(201);
}

#[laravel::test(app = common::create)]
async fn a_logged_in_user_is_sent_away_from_the_register_screen(app: Application) -> laravel::Result<()> {
    let user = common::make_user("ana@example.com").await?;

    app.get("/register").acting_as(&user).await.assert_redirect();

    Ok(())
}

fn without_registration() -> Application {
    common::configure().with_env("AUTH_REGISTER", "false").create()
}

#[laravel::test(app = without_registration)]
async fn registration_can_be_turned_off(app: Application) {
    app.get("/register").await.assert_not_found();
    app.post("/register").form(GOOD).await.assert_not_found();

    let (_, props) = common::screen(&app.get("/login").await);
    assert!(props.get("register-url").is_none());
}
