# Using csgt-auth

The framework authenticates; this package adds the routes, handlers and view that show the `@csgt/sidebar` auth screens (`<csgt-login>`, `<csgt-register>`, `<csgt-forgot-password>`, `<csgt-reset-password>`, `<csgt-confirm-password>`, `<csgt-verify-email>`).

## What the application adds

A package cannot register a session guard or know your user type, so the application does three things.

```toml
[dependencies]
csgt-auth = { git = "https://github.com/softlogic-gt/ui-rust", tag = "v0.3.0" }
```

```rust
// src/app.rs
Application::configure()
    .with_providers(|providers| {
        // Add .with_verification() when User derives MustVerifyEmail.
        providers.add(csgt_auth::AuthServiceProvider::<User>::new());
    })
    .with_auth(|auth, config| {
        auth.session::<model::Users<User>>();      // the guard: yours
        csgt_auth::pages(auth, config);            // marks the login and reset pages
        // csgt_auth::verification_pages::<User>(auth);  // only with MustVerifyEmail
    })
```

```rust
// The framework mails reset and verification links to this address.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}
```

- The `users` table needs `id`, `name`, `email`, `password`, `remember_token`, `created_at`, `updated_at`, and `active` (boolean, default true) unless `AUTH_REQUIRE_ACTIVE=false` ([ADR 0002](decisions/0002-inactive-users-cannot-log-in.md)). Registration inserts `name`, `email`, `password` and the timestamps, so other columns need defaults.
- `csgt_auth::pages` and `verification_pages` call the framework's hidden page-marking API because `#[laravel::auth::page]` rejects generic handlers ([ADR 0004](decisions/0004-framework-auth-and-sidebar-screens.md)). Mark `verification_pages` if and only if the user derives `MustVerifyEmail`; the framework refuses to serve otherwise.
- A layout named by `AUTH_LAYOUT` (default `layouts.app`) with a `content` block, loading `@csgt/sidebar` and registering its components. Override the screen view in `resources/views/vendor/csgt_auth/component.html`.
- A mail driver and a queue for the reset and verification mail, and a cache store shared between instances in production: reset tokens and login rate limits live in the cache.
- A route for the post-login page (`AUTH_HOME`, default `/home`).

## Routes

| Method and URL | Middleware | Screen or action |
|---|---|---|
| `GET /login`, `POST /login` | guest | `<csgt-login>`, login |
| `POST /logout` | auth | logout |
| `GET /register`, `POST /register` | guest | `<csgt-register>`, register (`AUTH_REGISTER`) |
| `GET /password/reset`, `POST /password/email` | none | `<csgt-forgot-password>`, send the link (`AUTH_RESET`) |
| `GET /password/reset/{token}`, `POST /password/reset` | none | `<csgt-reset-password>`, reset |
| `GET /password/confirm`, `POST /password/confirm` | auth | `<csgt-confirm-password>`, confirm (`AUTH_CONFIRM`) |
| `GET /email/verify`, `GET /email/verify/{id}/{hash}`, `POST /email/resend` | auth, throttle 6/min | with `with_verification()` |

JSON clients get `204` (login, logout, confirm, verify), `201` (register), `202` (resend), `422` and `429` with `Retry-After`.

## Configuration

| Variable | Default | PHP |
|---|---|---|
| `AUTH_LAYOUT` | `layouts.app` | the stubs' `@extends('layouts.app')` |
| `AUTH_HOME` | `/home` | `$redirectTo` |
| `AUTH_REGISTER`, `AUTH_RESET`, `AUTH_CONFIRM` | `true` | `Auth::routes([..])` |
| `AUTH_MAX_ATTEMPTS`, `AUTH_DECAY_MINUTES` | `5`, `1` | `maxAttempts`, `decayMinutes` |
| `AUTH_LOCALE` | `en` | `es` for the PHP texts |
| `AUTH_REQUIRE_ACTIVE` | `true` | none |
| `AUTH_TAGLINE` | none | the sidebar's `tagline` prop |

Registration is on by default for parity: set `AUTH_REGISTER=false` for a closed system.

## Reacting to registration

`POST /register` dispatches `csgt_auth::Registered { user_id, email }` after inserting the user, in the same database transaction, before logging them in. Listen to it to assign a default role:

```rust
use csgt_auth::Registered;
use laravel::event::{Event, listener};

#[listener]
pub async fn give_default_role(event: Event<Registered>) -> laravel::Result<()> {
    let user_id = event.user_id;
    db::query!("INSERT INTO user_roles (user_id, role) VALUES ({user_id}, 'client')").insert().await?;
    Ok(())
}
```

The event is `at_dispatch`, so every listener runs inside the transaction: an `Err` rolls the user back and fails the request, and the user is never left without the role. Keep listeners fast and do not send mail from them (see ADR 0005). Without listeners nothing changes.

## The god user

`sl@<project>.com.gt` (csgt-cancerbero) logs in like any user. A user with `users.active = false`, which is how csgt-cancerbero disables the god user, cannot log in.
