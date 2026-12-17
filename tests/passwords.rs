mod common;

use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn php() -> Value {
    common::fixture("passwords")
}

fn status() -> String {
    php()["forgot_known"]["params"]["status"]
        .as_str()
        .expect("php's status")
        .to_owned()
}

#[laravel::test(app = common::create)]
async fn the_forgot_password_screen_has_the_props_php_gives_it(app: Application) {
    let (component, props) = common::screen(&app.get("/password/reset").await);

    assert_eq!(component, "csgt-forgot-password");
    assert_eq!(
        common::props_without_csrf(&props),
        common::php_props(&php()["forgot_screen"])
    );
}

#[laravel::test(app = common::create)]
async fn the_email_must_be_valid(app: Application) {
    app.post("/password/email")
        .json(json!({"email": "nope"}))
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);
    app.post("/password/email")
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);
}

#[laravel::test(app = common::create)]
async fn a_known_and_an_unknown_address_get_the_same_answer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    common::make_user("ana@example.com").await?;

    let mut answers = Vec::new();
    for email in ["ana@example.com", "nobody@example.com"] {
        let response = app
            .post("/password/email")
            .from("/password/reset")
            .form([("email", email)])
            .await;
        response.assert_redirect_to("/password/reset");
        let (_, props) = common::screen(&app.get("/password/reset").with_cookies_from(&response).await);
        assert_eq!(props["status"], status());
        assert_eq!(props["errors"], json!({}));
        answers.push(common::props_without_csrf(&props));

        let json = app.post("/password/email").json(json!({"email": email})).await;
        json.assert_ok().assert_json_path("message", status());
    }
    // The same page, apart from the old input.
    answers[1]["old"] = answers[0]["old"].clone();
    assert_eq!(answers[0], answers[1]);

    // Only the known address got mail (the second request for it within a minute sends none).
    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);

    Ok(())
}

async fn reset_link(app: &Application, email: &str) -> String {
    let mail = mail::fake();
    app.post("/password/email")
        .form([("email", email)])
        .await
        .assert_redirect();

    mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone()
}

#[laravel::test(app = common::create)]
async fn the_reset_screen_has_the_props_php_gives_it(app: Application) {
    let response = app.get("/password/reset/abc123?email=ana%40example.com").await;
    let (component, props) = common::screen(&response);
    let mut expected = common::php_props(&php()["reset_screen"]);
    expected["token"] = json!("abc123");

    assert_eq!(component, "csgt-reset-password");
    assert_eq!(common::props_without_csrf(&props), expected);
}

#[laravel::test(app = common::create)]
async fn a_reset_screen_without_an_email_leaves_it_out(app: Application) {
    let (_, props) = common::screen(&app.get("/password/reset/abc123").await);

    assert!(props.get("email").is_none(), "PHP drops the null prop");
}

#[laravel::test(app = common::create)]
async fn the_reset_form_is_validated(app: Application) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;
    let token = reset_link(&app, "ana@example.com").await;
    let good = |field: &str, value: &str| {
        let mut form = json!({"token": token, "email": "ana@example.com", "password": "brand new pass", "password_confirmation": "brand new pass"});
        form[field] = json!(value);
        form
    };

    app.post("/password/reset")
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["token", "email", "password"]);
    app.post("/password/reset")
        .json(good("password", "short"))
        .await
        .assert_invalid(&["password"]);
    app.post("/password/reset")
        .json(good("password_confirmation", "different"))
        .await
        .assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_wrong_token_or_user_says_the_token_is_invalid_in_php_s_words(app: Application) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;
    let invalid = php()["reset_bad_token"]["body"]["errors"]["email"][0]
        .as_str()
        .expect("php's message")
        .to_owned();
    let form = |token: &str, email: &str| json!({"token": token, "email": email, "password": "brand new pass", "password_confirmation": "brand new pass"});

    app.post("/password/reset")
        .json(form("wrong", "ana@example.com"))
        .await
        .assert_status(422)
        .assert_json_path("errors.email.0", invalid.clone());
    // PHP names the unknown address; the framework does not tell, so both say the token is invalid.
    app.post("/password/reset")
        .json(form("wrong", "nobody@example.com"))
        .await
        .assert_json_path("errors.email.0", invalid.clone());

    let response = app
        .post("/password/reset")
        .from("/password/reset/wrong")
        .form([
            ("token", "wrong"),
            ("email", "ana@example.com"),
            ("password", "brand new pass"),
            ("password_confirmation", "brand new pass"),
        ])
        .await;
    response.assert_redirect_to("/password/reset/wrong");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn resetting_changes_the_password_logs_the_user_in_and_the_token_works_once(
    app: Application,
) -> laravel::Result<()> {
    common::make_user("ana@example.com").await?;
    let token = reset_link(&app, "ana@example.com").await;
    let form = [
        ("token", token.as_str()),
        ("email", "ana@example.com"),
        ("password", "brand new pass"),
        ("password_confirmation", "brand new pass"),
    ];

    let response = app.post("/password/reset").form(form).await;
    response.assert_redirect_to("/home").assert_authenticated();

    let hash: String = laravel::db::query!("SELECT password FROM users WHERE email = 'ana@example.com'")
        .select_one()
        .await?
        .expect("the user")
        .try_get("password")?;
    assert!(hash.starts_with("$2y$"));

    app.post("/login")
        .json(json!({"email": "ana@example.com", "password": "brand new pass"}))
        .await
        .assert_no_content();
    app.post("/login")
        .json(json!({"email": "ana@example.com", "password": "password"}))
        .await
        .assert_status(422);
    app.post("/password/reset").json(json!({"token": token, "email": "ana@example.com", "password": "another new pw", "password_confirmation": "another new pw"}))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn resetting_the_password_of_an_inactive_user_does_not_log_them_in(app: Application) -> laravel::Result<()> {
    common::make_user("off@example.com").await?;
    let token = reset_link(&app, "off@example.com").await;
    common::deactivate("off@example.com").await?;

    app.post("/password/reset")
        .form([
            ("token", token.as_str()),
            ("email", "off@example.com"),
            ("password", "brand new pass"),
            ("password_confirmation", "brand new pass"),
        ])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
