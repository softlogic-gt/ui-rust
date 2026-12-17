mod common;

use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn php() -> Value {
    common::fixture("verification")
}

async fn unverified(email: &str) -> laravel::Result<common::User> {
    let user = common::make_user(email).await?;
    laravel::db::query!("UPDATE users SET email_verified_at = NULL WHERE email = {email}")
        .update()
        .await?;

    common::User::find_or_fail(user.id).await
}

#[laravel::test(app = common::create)]
async fn guests_are_sent_to_the_login_screen(app: Application) {
    app.get("/email/verify").await.assert_redirect_to("/login");
    app.post("/email/resend").await.assert_redirect_to("/login");
}

#[laravel::test(app = common::create)]
async fn the_notice_has_the_props_php_gives_it_and_verified_users_go_home(app: Application) -> laravel::Result<()> {
    let user = unverified("new@example.com").await?;
    let (component, props) = common::screen(&app.get("/email/verify").acting_as(&user).await);

    assert_eq!(component, "csgt-verify-email");
    assert_eq!(common::props_without_csrf(&props), common::php_props(&php()["notice"]));

    let verified = common::make_user("old@example.com").await?;
    app.get("/email/verify")
        .acting_as(&verified)
        .await
        .assert_redirect_to("/home");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn resending_sends_one_link_and_says_so(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = unverified("new@example.com").await?;

    let response = app.post("/email/resend").acting_as(&user).from("/email/verify").await;
    response.assert_redirect_to("/email/verify");
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    let (_, props) = common::screen(
        &app.get("/email/verify")
            .acting_as(&user)
            .with_cookies_from(&response)
            .await,
    );
    assert_eq!(props["status"], php()["resend_screen"]["params"]["status"]);

    app.post("/email/resend")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(php()["resend_json"].as_u64().expect("a status") as u16);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn resending_to_a_verified_user_goes_home_without_mail(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = common::make_user("old@example.com").await?;

    app.post("/email/resend")
        .acting_as(&user)
        .await
        .assert_redirect_to("/home");
    app.post("/email/resend")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_no_content();
    assert!(mail.queued::<VerificationEmail>().is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn resending_is_throttled_to_six_a_minute(app: Application) -> laravel::Result<()> {
    let user = unverified("new@example.com").await?;

    for _ in 0..6 {
        app.post("/email/resend").acting_as(&user).await.assert_redirect();
    }
    app.post("/email/resend").acting_as(&user).await.assert_status(429);

    Ok(())
}

async fn link(app: &Application, user: &common::User) -> String {
    let mail = mail::fake();
    app.post("/email/resend").acting_as(user).await.assert_redirect();

    mail.queued::<VerificationEmail>()[0].mailable().url.clone()
}

#[laravel::test(app = common::create)]
async fn the_link_verifies_the_email_and_goes_home(app: Application) -> laravel::Result<()> {
    let user = unverified("new@example.com").await?;
    let url = link(&app, &user).await;

    app.get(&url).acting_as(&user).await.assert_redirect_to("/home");
    assert!(common::User::find_or_fail(user.id).await?.email_verified_at.is_some());

    // Opening it again is fine.
    app.get(&url).acting_as(&user).await.assert_redirect_to("/home");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn json_clients_get_204_from_the_link(app: Application) -> laravel::Result<()> {
    let user = unverified("new@example.com").await?;
    let url = link(&app, &user).await;

    app.get(&url).acting_as(&user).json(json!({})).await.assert_no_content();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_tampered_link_or_another_users_link_is_forbidden(app: Application) -> laravel::Result<()> {
    let user = unverified("new@example.com").await?;
    let other = unverified("other@example.com").await?;
    let url = link(&app, &user).await;

    app.get(url.replace("signature=", "signature=0"))
        .acting_as(&user)
        .await
        .assert_status(403);
    app.get(&url).acting_as(&other).await.assert_status(403);
    app.get(format!("/email/verify/{}/{}", user.id, "0".repeat(40)))
        .acting_as(&user)
        .await
        .assert_status(403);
    app.get(&url).await.assert_redirect_to("/login");

    Ok(())
}
