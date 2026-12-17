# Changelog

All notable changes to this package are documented here. Versions follow the `laravel-rust` minor they support (`0.3.x` ↔ `laravel-rust 0.3`).

## Unreleased

- Repository created from the csgt package template.
- `AuthServiceProvider<U>`, `pages` and `verification_pages`: login, registration, password reset, password confirmation and email verification routes, handlers and the Vue screens of `@csgt/sidebar`, on the framework's auth.
- Users with `users.active = false` get the wrong-password response (`AUTH_REQUIRE_ACTIVE`).
- Parity fixtures and harness for `csgt/ui` `v4.1000.27`.
