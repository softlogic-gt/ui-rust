mod common;

use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn php() -> Value {
    common::fixture("confirm")
}

#[laravel::test(app = common::create)]
async fn guests_are_sent_to_the_login_screen(app: Application) {
    app.get("/password/confirm").await.assert_redirect_to("/login");
    app.post("/password/confirm")
        .json(json!({"password": "x"}))
        .await
        .assert_status(401);
}

#[laravel::test(app = common::create)]
async fn the_confirm_screen_has_the_props_php_gives_it(app: Application) -> laravel::Result<()> {
    let user = common::make_user("ana@example.com").await?;
    let response = app.get("/password/confirm").acting_as(&user).await;
    let (component, props) = common::screen(&response);

    assert_eq!(component, "csgt-confirm-password");
    assert_eq!(common::props_without_csrf(&props), common::php_props(&php()["screen"]));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_password_must_be_the_users(app: Application) -> laravel::Result<()> {
    let user = common::make_user("ana@example.com").await?;

    app.post("/password/confirm")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["password"]);
    app.post("/password/confirm")
        .acting_as(&user)
        .json(json!({"password": "nope"}))
        .await
        .assert_status(422)
        .assert_invalid(&["password"]);

    let response = app
        .post("/password/confirm")
        .acting_as(&user)
        .from("/password/confirm")
        .form([("password", "nope")])
        .await;
    response.assert_redirect_back_with_errors(&["password"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn confirming_redirects_to_the_intended_page_or_home_and_json_gets_204(app: Application) -> laravel::Result<()> {
    let user = common::make_user("ana@example.com").await?;

    let response = app
        .post("/password/confirm")
        .acting_as(&user)
        .form([("password", "password")])
        .await;
    response
        .assert_redirect_to(php()["success"]["location"].as_str().expect("php's redirect"))
        .assert_session_present("auth.password_confirmed_at");
    app.post("/password/confirm")
        .acting_as(&user)
        .json(json!({"password": "password"}))
        .await
        .assert_no_content();

    let intended = app
        .get("/password/confirm")
        .with_session(json!({"url.intended": "http://localhost/profile"}))
        .acting_as(&user)
        .await;
    app.post("/password/confirm")
        .acting_as(&user)
        .with_cookies_from(&intended)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/profile");

    Ok(())
}
