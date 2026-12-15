/// The texts this package writes. The sidebar's own labels are translated in the browser from `lang/*.json`.
#[derive(Debug, PartialEq, Eq)]
pub struct Messages {
    /// `auth.failed`.
    pub failed: &'static str,
    /// `auth.throttle`, with `:seconds`.
    pub throttle: &'static str,
    /// `passwords.sent`.
    pub reset_link_sent: &'static str,
    /// `passwords.reset`.
    pub password_reset: &'static str,
    /// `passwords.token`.
    pub invalid_token: &'static str,
    /// The `resent` flash text of the verification notice.
    pub verification_sent: &'static str,
}

const EN: Messages = Messages {
    failed: "These credentials do not match our records.",
    throttle: "Too many login attempts. Please try again in :seconds seconds.",
    reset_link_sent: "We have emailed your password reset link.",
    password_reset: "Your password has been reset.",
    invalid_token: "This password reset token is invalid.",
    verification_sent: "A fresh verification link has been sent to your email address.",
};

// The Spanish texts of `csgt/ui`'s lang stubs (`es/auth.php`, `es/passwords.php`, `es.json`).
const ES: Messages = Messages {
    failed: "Las credenciales son incorrectas.",
    throttle: "Demasiados intentos.  Porfavor intente de nuevo en :seconds segundos.",
    reset_link_sent: "Se ha enviado el link para reiniciar su contraseña",
    password_reset: "La contraseña ha sido reiniciada",
    invalid_token: "El token es inválido o ya se venció",
    verification_sent: "Se envió un nuevo enlace de verificación a tu correo electrónico.",
};

impl Messages {
    /// The texts for `locale` (`es`, else English).
    pub fn of(locale: &str) -> &'static Self {
        if locale.eq_ignore_ascii_case("es") { &ES } else { &EN }
    }

    pub fn throttle_in(&self, seconds: u64) -> String {
        self.throttle.replace(":seconds", &seconds.to_string())
    }
}
