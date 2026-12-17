use laravel::config::Section;

/// Settings of the auth screens, read from the environment.
#[derive(Debug, Clone, Section)]
pub struct AuthSettings {
    /// The view the screens extend (it must have a `content` block). The app's own layout, as in PHP's `layouts/app`.
    #[env("AUTH_LAYOUT", default = "layouts.app")]
    pub layout: String,
    /// Where login, registration and a password reset send the user when no page was intended (PHP's `$redirectTo`).
    #[env("AUTH_HOME", default = "/home")]
    pub home: String,
    /// `Auth::routes(['register' => ..])`.
    #[env("AUTH_REGISTER", default = true)]
    pub register: bool,
    /// `Auth::routes(['reset' => ..])`: the forgot and reset password screens.
    #[env("AUTH_RESET", default = true)]
    pub reset: bool,
    /// `Auth::routes(['confirm' => ..])`: the password confirmation screen.
    #[env("AUTH_CONFIRM", default = true)]
    pub confirm: bool,
    /// Failed logins allowed per email address and IP address (`ThrottlesLogins::maxAttempts`).
    #[env("AUTH_MAX_ATTEMPTS", default = 5)]
    pub max_attempts: u32,
    /// The minutes a failed login counts for (`ThrottlesLogins::decayMinutes`).
    #[env("AUTH_DECAY_MINUTES", default = 1)]
    pub decay_minutes: u32,
    /// The language of the texts this package writes: `en` or `es`.
    #[env("AUTH_LOCALE", default = "en")]
    pub locale: String,
    /// Reject `users.active = false` as a wrong password (see docs/decisions/0002).
    #[env("AUTH_REQUIRE_ACTIVE", default = true)]
    pub require_active: bool,
    /// The brand panel's tagline.
    #[env("AUTH_TAGLINE")]
    pub tagline: Option<String>,
}
