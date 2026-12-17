# Parity with `csgt/ui` `v4.1000.27`

One row per PHP feature. Status: `done`, `changed` (done, deliberately different), `moved` (belongs to another package or to the app), or `dropped` (with the reason).

The fixtures in `parity/fixtures/` come from `parity/run.sh`: it installs the PHP package, boots it with the sidebar's stub controllers (`Auth::routes(['verify' => true])`) and records each answer. Cases run offline (`--network none`) on in-memory SQLite. The `login` fixture includes a `$2y$` bcrypt hash PHP made; `login::a_user_whose_password_hash_php_made_logs_in` signs in with it.

## `AuthenticatesUsers` and `ThrottlesLogins`

| PHP | Rust | Test | Status |
|---|---|---|---|
| `showLoginForm` | `GET /login`, `<csgt-login>` with `action`, `csrf`, `errors`, `old.email`, `forgot-url`, `register-url` | `login::the_login_screen_has_the_props_php_gives_it` | done |
| `login`, `validateLogin`: `email` and `password` required | `ValidRequest<Login>` | `login::missing_fields_are_invalid` | done |
| `attemptLogin`, `credentials`, `guard`, `username` (`email`) | `Auth::validate` then `Auth::login(..).remember(..)`; the field is `email` | `login::a_user_whose_password_hash_php_made_logs_in` | done |
| `sendLoginResponse`, `authenticated`, `redirectPath`: intended URL or `/home`; JSON `204` | intended URL else `AUTH_HOME`; JSON `204`; sets `auth.password_confirmed_at` | `login::logging_in_goes_to_the_intended_page_or_the_configured_home`, `login::json_clients_get_204_on_success_and_the_failed_message_on_error` | done |
| `sendFailedLoginResponse`: `ValidationException` on `email`, `auth.failed` | the same error on `email`, `es` text equal to the fixture | `login::a_wrong_password_and_an_unknown_user_get_the_same_screen_as_php` | done |
| `logout`, `loggedOut`: redirect `/`, JSON `204` | `POST /logout` | `login::logging_out_redirects_home_and_json_gets_204` | done |
| `hasTooManyLoginAttempts`, `incrementLoginAttempts`, `clearLoginAttempts`, `limiter`, `maxAttempts` (5), `decayMinutes` (1) | `rate_limit::{check, hit, clear}`, `AUTH_MAX_ATTEMPTS`, `AUTH_DECAY_MINUTES` | `login::the_sixth_failed_attempt_is_locked_out_with_php_s_message`, `settings::the_lockout_limits_are_configurable` | done |
| `throttleKey`: lowercase email + IP | `login:{email}\|{ip}` | `login::a_successful_login_clears_the_failed_attempts` | done |
| `sendLockoutResponse`: `429`, `auth.throttle` with `:seconds` | web: back with the message on `email`; JSON `429` with `Retry-After` | `login::the_sixth_failed_attempt_is_locked_out_with_php_s_message` | changed: the framework's limiter is a token bucket, so the seconds differ from PHP's fixed window (59 in the fixture) |
| `fireLockoutEvent` | no event | | dropped (the framework has no `Lockout` event) |
| Inactive users (not in PHP) | rejected as a wrong password | `login::an_inactive_user_with_the_right_password_gets_the_wrong_password_response` | changed: [ADR 0002](decisions/0002-inactive-users-cannot-log-in.md) |

## `RegistersUsers`, `RedirectsUsers`

| PHP | Rust | Test | Status |
|---|---|---|---|
| `showRegistrationForm` | `GET /register`, `<csgt-register>` (`login-url`, old `name`, `email`) | `register::the_register_screen_has_the_props_php_gives_it` | done |
| `register`, stub `validator` (`name` max 255, `email` max 255 unique, `password` min 8 confirmed) and `create` (`Hash::make`) | `register` handler; INSERT into `users`, then `Auth::validate` and `Auth::login` | `register::the_fields_php_validates_are_validated`, `register::registering_creates_a_user_with_a_bcrypt_hash_logs_in_and_sends_the_verification_link` | done |
| `registered`, `guard`: `201` JSON | JSON `201` | `register::registering_creates_a_user_with_a_bcrypt_hash_logs_in_and_sends_the_verification_link` | done |
| `Registered` event sends the verification mail | `register_and_verify` with `with_verification()` | `register::registering_creates_a_user_with_a_bcrypt_hash_logs_in_and_sends_the_verification_link` | done |
| `redirectPath`, `$redirectTo = '/home'` | `AUTH_HOME` | `settings::the_home_path_is_configurable` | done |
| `Auth::routes(['register' => false])` | `AUTH_REGISTER=false` | `routes::the_routes_php_registers_exist` | done |
| Registration is on by default | on by default for parity; turn it off for closed systems | | done |

## `SendsPasswordResetEmails`, `ResetsPasswords`

| PHP | Rust | Test | Status |
|---|---|---|---|
| `showLinkRequestForm` | `GET /password/reset`, `<csgt-forgot-password>` | `passwords::the_forgot_password_screen_has_the_props_php_gives_it` | done |
| `sendResetLinkEmail`, `validateEmail`, `credentials`, `broker`; `sendResetLinkResponse` (status, JSON `message`) | `Passwords::send_reset_link`; status flash, JSON `message` | `passwords::a_known_and_an_unknown_address_get_the_same_answer` | done |
| `sendResetLinkFailedResponse`: error "can't find a user" | the same answer as success | `passwords::a_known_and_an_unknown_address_get_the_same_answer` | changed: never reveals whether an account exists |
| `showResetForm`: `token`, `email` | `GET /password/reset/{token}?email=`, `<csgt-reset-password>`, `email` omitted when absent | `passwords::the_reset_screen_has_the_props_php_gives_it`, `passwords::a_reset_screen_without_an_email_leaves_it_out` | done |
| `reset`, `rules`, `credentials`, `resetPassword`, `setUserPassword`, `sendResetResponse`: stores the hash, logs the user in, `/home`, JSON `message` | `Passwords::reset` then `Auth::login` | `passwords::resetting_changes_the_password_logs_the_user_in_and_the_token_works_once` | done |
| `sendResetFailedResponse`: invalid token on `email` | `invalid("email", ..)` with the `es` text of the fixture | `passwords::a_wrong_token_or_user_says_the_token_is_invalid_in_php_s_words` | done |
| Reset of an inactive user (not in PHP) | password stored, not logged in, redirected to `/login` | `passwords::resetting_the_password_of_an_inactive_user_does_not_log_them_in` | changed: ADR 0002 |
| Stub `password_resets` migration | the framework stores tokens in the cache (`passwords.md`) | | dropped (no table; use a shared cache store in production) |
| `validationErrorMessages`, `.env` locale texts `es` | `Messages` (`en`, `es`) for the texts this package writes; validation messages stay English | `settings::english_is_the_other_language_of_the_texts` | changed: no translation system yet ([upstream-requests](upstream-requests.md)) |

## `ConfirmsPasswords`, `VerifiesEmails`

| PHP | Rust | Test | Status |
|---|---|---|---|
| `showConfirmForm` | `GET /password/confirm`, `<csgt-confirm-password>` (`forgot-url`) | `confirm::the_confirm_screen_has_the_props_php_gives_it` | done |
| `confirm`, `rules` (`current_password`), `resetPasswordConfirmationTimeout`, `validationErrorMessages` | `current_password` rule, sets `auth.password_confirmed_at`; intended URL else home; JSON `204` | `confirm::confirming_redirects_to_the_intended_page_or_home_and_json_gets_204`, `confirm::the_password_must_be_the_users` | done |
| `VerifiesEmails::show` | `GET /email/verify`, `<csgt-verify-email>`; verified users go home | `verification::the_notice_has_the_props_php_gives_it_and_verified_users_go_home` | done |
| `verify`, `verified` | `EmailVerification::verify`; home, JSON `204`; signature and user checked by the framework | `verification::the_link_verifies_the_email_and_goes_home`, `verification::a_tampered_link_or_another_users_link_is_forbidden` | done |
| `resend`: throttle `6,1`; JSON `202` | `POST /email/resend`, `Throttle::per_minute(6)`; JSON `202` | `verification::resending_sends_one_link_and_says_so`, `verification::resending_is_throttled_to_six_a_minute` | done |

## Stub controllers and routes

| PHP | Rust | Status |
|---|---|---|
| `LoginController` | `handlers::{show_login, login, logout}` | done |
| `RegisterController` | `handlers::{show_register, register, register_and_verify}` | done |
| `ForgotPasswordController` | `handlers::{show_forgot_password, send_reset_link}` | done |
| `ResetPasswordController` | `handlers::{show_reset_password, reset_password}` | done |
| `ConfirmPasswordController` | `handlers::{show_confirm, confirm}` | done |
| `VerificationController` | `handlers::{notice, verify, resend}` | done |
| `RendersAuthComponent` and `component.blade.php` | `Screen` and `resources/views/component.html` (props as one JSON attribute, [ADR 0003](decisions/0003-props-are-json-never-printed-values.md)) | changed |
| `AuthRouteMethods` (`auth`, `resetPassword`, `confirmPassword`, `emailVerification`) and `routes.stub`: URLs, methods, `guest` and `auth` middleware, `throttle:6,1` | `routes::mount`; same 14 URLs and methods | done |
| Middleware `RedirectIfAuthenticated` (guests only), `Authenticate` | `RedirectIfAuthenticated`, `Authenticate`; guests go to the app's `home`-marked page else `/` | done |
| Registering the guard, `config/auth.php` | the application's `with_auth` ([docs/usage.md](usage.md)) | moved (a package cannot register guards) |
| `ui:auth` command (`AuthCommand`, `ControllersCommand`, `UiCommand`) copying controllers, views, routes and lang | nothing to copy: the package is the controllers | dropped |
| Presets `Bootstrap`, `AdminLTE`, `React`, `Vue`, `Sidebar` and their stubs | the app-template uses Vue and `@csgt/sidebar` | moved (csgt-utils/app-template) or dropped (Bootstrap, AdminLTE, React: not used) |
| Stubs `HomeController`, `ProfileController`, `Catalogs/*`, `Controller` | the application's own pages | dropped |
| Seeders `GodSeeder`, `InitialSeeder`, `MenuSeeder`, `ModulesSeeder`, `PermissionsSeeder`, `ModulePermissionsSeeder`, `Sections`, `DatabaseSeeder` | csgt-cancerbero (god user `sl@<project>.com.gt`, modules, permissions, menu) | moved |
| `langs/es.json`, `langs/es/*` | the `es` texts this package writes are in `src/messages.rs`; the sidebar translates its own labels | changed |
| `UiServiceProvider` | `AuthServiceProvider::<User>` | done |
