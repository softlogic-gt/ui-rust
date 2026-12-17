# Changelog

All notable changes to this package are documented here. Versions follow the `laravel-rust` minor they support (`0.3.x` ↔ `laravel-rust 0.3`).

## Unreleased

- Repository created from the csgt package template.
- `AuthServiceProvider<U>`, `pages` and `verification_pages`: login, registration, password reset, password confirmation and email verification routes, handlers and the Vue screens of `@csgt/sidebar`, on the framework's auth.
- Users with `users.active = false` get the wrong-password response (`AUTH_REQUIRE_ACTIVE`).
- `Registered { user_id, email }` event, dispatched by `POST /register` inside the user insert's transaction, so an app's listener can assign a default role and a failing listener rolls the user back (ADR 0005).
- Parity fixtures and harness for `csgt/ui` `v4.1000.27`.
