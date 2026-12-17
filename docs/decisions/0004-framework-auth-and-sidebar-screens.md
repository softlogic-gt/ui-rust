# 0004. Framework auth, the sidebar's screens, and a package generic over the user

- Status: accepted
- Date: 2026-12-15

## Context

`csgt/ui` copied Laravel's auth controllers (`AuthenticatesUsers`, `ThrottlesLogins`, `RegistersUsers`, `SendsPasswordResetEmails`, `ResetsPasswords`, `VerifiesEmails`, `ConfirmsPasswords`) and rendered `@csgt/sidebar`'s Vue screens through a `component` view. `laravel-rust` 0.3 already authenticates, throttles (`rate_limit`), remembers, resets passwords (`Passwords<U>`), verifies email (`EmailVerification<U>`) and confirms passwords (`current_password`). A package cannot register the session guard (`packages.md`); only the application does, with `with_auth`, for its own user type.

## Decision

- The package reimplements none of that. Its handlers call `Auth<U>`, `Passwords<U>`, `EmailVerification<U>`, `rate_limit` and the validation rules, and add what PHP's traits added around them: the redirects, the status flashes, the JSON statuses (204, 201, 202, 429), the lockout message, and the props of the Vue screens.
- The application's user type is a parameter: `AuthServiceProvider::<User>::new()`. Handlers are generic functions (`login::<User>`), which `HandlerId` tells apart per type. The package never defines a user model; it reads and writes `users` with SQL for the two things the framework cannot do for it (registration's INSERT, the `active` check).
- `#[laravel::auth::page(..)]` refuses generic functions ("a safe async function without generic parameters", `laravel-rust-http-macros` `auth_page.rs`), so the package marks pages through the macro's own expansion target, `AuthConfig::__page` and `__PageKind` (public, `#[doc(hidden)]`). The application calls `csgt_auth::pages(auth, config)` in `with_auth`, and `csgt_auth::verification_pages::<User>(auth)` when the user derives `MustVerifyEmail`. This is the one use of a hidden API; it is listed in `docs/upstream-requests.md` and a test boots an app on it. Re-check it on each `laravel-rust` upgrade.
- Verification is opt-in per application (`with_verification()`), because the framework refuses to serve when `MustVerifyEmail` and the `verify_email` page disagree.
- URLs are PHP's (`/login`, `/password/reset`, `/email/verify/{id}/{hash}`...), constants in `src/screen.rs`: routes have no names in this framework, and existing links and bookmarks keep working.
- Texts the package writes come from a small table (`en`, `es`; `AUTH_LOCALE`). The `es` strings are the ones in `csgt/ui`'s lang stubs, and the tests compare them with the PHP fixtures. Validation messages stay the framework's English: they are baked into attributes, and translation is the `csgt-lang` question (D7).

## Consequences

- The package is small and follows framework upgrades, but behaves differently from PHP where the framework does (see the `changed` rows in `docs/parity.md`): token-bucket throttling, no "email not found" disclosure.
- Applications must implement `From<&User> for Address` (the framework needs it for reset and verification mail).
- The `login` handler needs the `users` table to have `active` unless `AUTH_REQUIRE_ACTIVE=false`.
