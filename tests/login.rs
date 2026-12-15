mod common;

use laravel::testing::prelude::*;
use serde_json::{Value, json};

const PASSWORD: &str = "password";

fn php() -> Value {
    common::fixture("login")
}

#[laravel::test(app = common::create)]
async fn the_login_screen_has_the_props_php_gives_it(app: Application) {
    let response = app.get("/login").await;
    response.assert_ok();

    let (component, props) = common::screen(&response);

    assert_eq!(component, "csgt-login");
    assert_eq!(common::props_without_csrf(&props), common::php_props(&php()["screen"]));
    assert!(props["csrf"].as_str().is_some_and(|token| !token.is_empty()));
}

#[laravel::test(app = common::create)]
async fn a_user_whose_password_hash_php_made_logs_in(app: Application) -> laravel::Result<()> {
    let php = php();
    let hash = php["hash"].as_str().expect("a hash");
    assert!(hash.starts_with("$2y$"), "the fixture holds a PHP bcrypt hash");
    common::make_user_with_hash(php["email"].as_str().expect("an email"), hash).await?;

    let response = app
        .post("/login")
        .form([
            ("email", php["email"].as_str().expect("an email")),
            ("password", php["password"].as_str().expect("a password")),
            ("remember", "1"),
        ])
        .await;

    response
        .assert_redirect_to(php["success"]["location"].as_str().expect("php's redirect"))
        .assert_authenticated()
        .assert_cookie_present("remember_web");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn logging_in_goes_to_the_intended_page_or_the_configured_home(app: Application) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;
    let form = [("email", "ana@example.com"), ("password", PASSWORD)];

    app.post("/login").form(form).await.assert_redirect_to("/home");

    let guest = app.get("/password/confirm").await;
    guest.assert_redirect_to("/login");
    app.post("/login")
        .with_cookies_from(&guest)
        .form(form)
        .await
        .assert_redirect_to("/password/confirm");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_wrong_password_and_an_unknown_user_get_the_same_screen_as_php(app: Application) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;
    let php = php();

    for (email, expected) in [
        ("ana@example.com", &php["failure"]),
        ("nobody@example.com", &php["unknown_user"]),
    ] {
        let response = app
            .post("/login")
            .from("/login")
            .form([("email", email), ("password", "wrong")])
            .await;
        response.assert_redirect_to("/login").assert_guest();

        let screen = app.get("/login").with_cookies_from(&response).await;
        let (_, props) = common::screen(&screen);

        assert_eq!(
            common::props_without_csrf(&props),
            common::php_props(expected),
            "for {email}"
        );
    }

    Ok(())
}

#[laravel::test(app = common::create)]
async fn missing_fields_are_invalid(app: Application) {
    app.post("/login")
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["email", "password"]);
}

#[laravel::test(app = common::create)]
async fn json_clients_get_204_on_success_and_the_failed_message_on_error(app: Application) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;
    let failed = "Las credenciales son incorrectas.";

    app.post("/login")
        .json(json!({"email": "ana@example.com", "password": "wrong"}))
        .await
        .assert_status(422)
        .assert_json_path("errors.email.0", failed)
        .assert_json_path("message", failed);
    app.post("/login")
        .json(json!({"email": "ana@example.com", "password": PASSWORD}))
        .await
        .assert_no_content()
        .assert_authenticated();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn logging_out_redirects_home_and_json_gets_204(app: Application) -> laravel::Result<()> {
    let user = common::make_user("ana@example.com").await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();
    app.post("/logout")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_no_content();
    app.post("/logout").json(json!({})).await.assert_status(401);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_logged_in_user_is_sent_away_from_the_login_screen(app: Application) -> laravel::Result<()> {
    let user = common::make_user("ana@example.com").await?;

    app.get("/login").acting_as(&user).await.assert_redirect();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_sixth_failed_attempt_is_locked_out_with_php_s_message(app: Application) -> laravel::Result<()> {
    common::make_user("bob@example.com").await?;
    common::make_user("ana@example.com").await?;
    let attempt = |email: &'static str, password: &'static str| {
        app.post("/login").json(json!({"email": email, "password": password}))
    };

    for _ in 0..5 {
        attempt("Bob@Example.com", "wrong").await.assert_status(422);
    }

    let locked = attempt("bob@example.com", "wrong").await;
    locked.assert_status(429);
    let message = locked.json()["errors"]["email"][0]
        .as_str()
        .expect("a message")
        .to_owned();
    let template = php()["throttle"][5]["body"]["errors"]["email"][0]
        .as_str()
        .expect("php's message")
        .to_owned();
    let words = |text: &str| text.split_whitespace().take(7).collect::<Vec<_>>().join(" ");
    assert_eq!(words(&message), words(&template));
    assert!(message.ends_with("segundos."), "{message}");
    locked.assert_header_present("retry-after");

    // The right password does not get through either, and another address from the same IP is not locked.
    attempt("bob@example.com", PASSWORD)
        .await
        .assert_status(429)
        .assert_guest();
    attempt("ana@example.com", PASSWORD).await.assert_no_content();

    app.travel(2.minutes());
    attempt("bob@example.com", PASSWORD).await.assert_no_content();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_web_lockout_goes_back_to_the_form_with_the_message(app: Application) -> laravel::Result<()> {
    common::make_user("bob@example.com").await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", "bob@example.com"), ("password", "wrong")])
            .await;
    }
    let locked = app
        .post("/login")
        .from("/login")
        .form([("email", "bob@example.com"), ("password", "wrong")])
        .await;
    locked.assert_redirect_to("/login");

    let (_, props) = common::screen(&app.get("/login").with_cookies_from(&locked).await);
    assert!(
        props["errors"]["email"][0]
            .as_str()
            .is_some_and(|text| text.starts_with("Demasiados intentos"))
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_successful_login_clears_the_failed_attempts(app: Application) -> laravel::Result<()> {
    common::make_user("bob@example.com").await?;
    let attempt = |password: &'static str| {
        app.post("/login")
            .json(json!({"email": "bob@example.com", "password": password}))
    };

    for _ in 0..4 {
        attempt("wrong").await.assert_status(422);
    }
    attempt(PASSWORD).await.assert_no_content();
    for _ in 0..5 {
        attempt("wrong").await.assert_status(422);
    }

    Ok(())
}

#[laravel::test(app = common::create)]
async fn an_inactive_user_with_the_right_password_gets_the_wrong_password_response(
    app: Application,
) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;
    common::make_user("off@example.com").await?;
    common::deactivate("off@example.com").await?;

    let failed = async |email: &str, password: &str| {
        let response = app
            .post("/login")
            .from("/login")
            .form([("email", email), ("password", password)])
            .await;
        response
            .assert_redirect_to("/login")
            .assert_guest()
            .assert_cookie_missing("remember_web");
        let (_, props) = common::screen(&app.get("/login").with_cookies_from(&response).await);

        common::props_without_csrf(&props)
    };

    let wrong_password = failed("ana@example.com", "wrong").await;
    let mut inactive = failed("off@example.com", PASSWORD).await;
    // Only the typed email differs.
    inactive["old"]["email"] = json!("ana@example.com");

    assert_eq!(inactive, wrong_password);

    let json_response = app
        .post("/login")
        .json(json!({"email": "off@example.com", "password": PASSWORD}))
        .await;
    json_response
        .assert_status(422)
        .assert_json_path("errors.email.0", "Las credenciales son incorrectas.")
        .assert_guest();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn failed_logins_of_an_inactive_user_count_towards_the_lockout(app: Application) -> laravel::Result<()> {
    common::make_user("off@example.com").await?;
    common::deactivate("off@example.com").await?;
    let attempt = || {
        app.post("/login")
            .json(json!({"email": "off@example.com", "password": PASSWORD}))
    };

    for _ in 0..5 {
        attempt().await.assert_status(422);
    }
    attempt().await.assert_status(429);

    Ok(())
}

fn without_the_active_check() -> Application {
    common::configure().with_env("AUTH_REQUIRE_ACTIVE", "false").create()
}

#[laravel::test(app = without_the_active_check)]
async fn the_active_check_can_be_turned_off(app: Application) -> laravel::Result<()> {
    common::make_user("off@example.com").await?;
    common::deactivate("off@example.com").await?;

    app.post("/login")
        .json(json!({"email": "off@example.com", "password": PASSWORD}))
        .await
        .assert_no_content();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_old_email_with_vue_delimiters_comes_back_unchanged(app: Application) {
    let typed = "{{ constructor.constructor('alert(1)')() }}\u{200b}{{7*7}}\"'<b>";
    let response = app
        .post("/login")
        .from("/login")
        .form([("email", typed), ("password", "wrong")])
        .await;

    let screen = app.get("/login").with_cookies_from(&response).await;
    let (_, props) = common::screen(&screen);

    assert_eq!(props["old"]["email"], typed);
    screen.assert_dont_see("<b>");
}
