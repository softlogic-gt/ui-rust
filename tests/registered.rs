mod common;

use csgt_auth::Registered;
use laravel::db;
use laravel::event::Event;
use laravel::testing::prelude::*;

const FORM: [(&str, &str); 4] = [
    ("name", "New User"),
    ("email", "new@example.com"),
    ("password", "long enough pw"),
    ("password_confirmation", "long enough pw"),
];

/// An app whose hook gives every new user the `client` role.
fn assigning() -> Application {
    common::configure()
        .with_events(|events, _| {
            events.listen_at_dispatch(async |event: Event<Registered>| -> laravel::Result<()> {
                let user_id = event.user_id;
                db::query!("INSERT INTO user_roles (user_id, role) VALUES ({user_id}, 'client')")
                    .insert()
                    .await?;

                Ok(())
            });
        })
        .create()
}

/// An app whose hook always fails.
fn failing() -> Application {
    common::configure()
        .with_events(|events, _| {
            events.listen_at_dispatch(async |_: Event<Registered>| -> laravel::Result<()> {
                Err(laravel::Error::msg("no role can be assigned"))
            });
        })
        .create()
}

#[laravel::test(app = assigning)]
async fn the_apps_hook_assigns_a_role_to_the_new_user(app: Application) -> laravel::Result<()> {
    app.post("/register").form(FORM.to_vec()).await.assert_redirect();

    let roles = db::query!(
        "SELECT r.role FROM user_roles r JOIN users u ON u.id = r.user_id WHERE u.email = 'new@example.com'"
    )
    .select()
    .await?;
    assert_eq!(roles.len(), 1);
    assert_eq!(roles[0].try_get::<String>("role")?, "client");

    Ok(())
}

#[laravel::test(app = failing)]
async fn a_failing_hook_leaves_no_user_behind(app: Application) -> laravel::Result<()> {
    app.post("/register").form(FORM.to_vec()).await.assert_status(500);

    let users = db::query!("SELECT id FROM users WHERE email = 'new@example.com'")
        .select()
        .await?;
    assert!(users.is_empty());

    Ok(())
}
