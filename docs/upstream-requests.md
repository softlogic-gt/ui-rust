# Wanted from `laravel/rust`

One line per thing this package would ask the framework for, with the evidence.

- Let `#[laravel::auth::page(..)]` go on generic handlers, or export a supported way to mark a page from code. A package is generic over the application's user type (`login::<User>`), and the macro rejects generic functions (`laravel-rust-http-macros-0.3.0/src/auth_page.rs`: "without generic parameters"), so `csgt_auth::pages` calls the hidden `AuthConfig::__page` ([ADR 0004](decisions/0004-framework-auth-and-sidebar-screens.md)).
- Let `Redirect::intended` take a path as its fallback. It takes a route handler (`laravel-rust-http-0.3.0/src/auth/redirect.rs`), and PHP's `$redirectTo` is a path (`/home`); the package pulls the `url.intended` session key itself (`src/handlers/mod.rs`, guarded by `logging_in_goes_to_the_intended_page_or_the_configured_home`).
- A message catalogue for the framework's own texts ("These credentials do not match our records.", the validation messages). The package translates only what it writes ([ADR 0004](decisions/0004-framework-auth-and-sidebar-screens.md)).
- A fixed-window variant of `rate_limit`. `ThrottlesLogins` locks for the whole decay after `maxAttempts` hits; the token bucket frees one attempt every `decay / max` ([docs/parity.md](parity.md), `changed`).
