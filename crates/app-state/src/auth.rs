//! Acceso a la cuenta. Las UI usan esto en lugar de hablar con Supabase.

pub use caudal_supabase::{
    Session, SessionUser, SignUpOutcome, SupabaseClient, SupabaseConfig, SupabaseError,
};

use crate::i18n::Lang;

/// Contraseña mínima de Supabase por defecto.
pub const MIN_PASSWORD_LEN: usize = 6;

pub fn client() -> SupabaseClient {
    SupabaseClient::new(SupabaseConfig::development())
}

/// Mensaje comprensible para los errores de acceso más comunes.
pub fn error_message(error: &SupabaseError, lang: Lang) -> String {
    let es = lang == Lang::Es;
    let known = match error {
        SupabaseError::Http(_) => Some(if es {
            "Sin conexión. Revisa tu internet e inténtalo de nuevo."
        } else {
            "No connection. Check your internet and try again."
        }),
        SupabaseError::NotSignedIn => Some(if es {
            "Inicia sesión para continuar."
        } else {
            "Sign in to continue."
        }),
        SupabaseError::Api { code, .. } => match code.as_deref() {
            Some("invalid_credentials") => Some(if es {
                "Correo o contraseña incorrectos."
            } else {
                "Wrong email or password."
            }),
            Some("email_not_confirmed") => Some(if es {
                "Confirma tu correo antes de entrar."
            } else {
                "Confirm your email before signing in."
            }),
            Some("user_already_exists" | "email_exists") => Some(if es {
                "Ya existe una cuenta con ese correo."
            } else {
                "An account with that email already exists."
            }),
            Some("weak_password") => Some(if es {
                "La contraseña es demasiado débil."
            } else {
                "The password is too weak."
            }),
            Some("over_email_send_rate_limit" | "over_request_rate_limit") => Some(if es {
                "Demasiados intentos. Espera un momento."
            } else {
                "Too many attempts. Wait a moment."
            }),
            Some("otp_expired") => Some(if es {
                "El código expiró o no es válido."
            } else {
                "The code expired or is not valid."
            }),
            Some("validation_failed" | "email_address_invalid") => Some(if es {
                "Revisa el correo escrito."
            } else {
                "Check the email address."
            }),
            _ => None,
        },
        _ => None,
    };
    known.map_or_else(|| error.to_string(), str::to_owned)
}

/// Intentos fallidos seguidos antes de pedir una espera.
pub const MAX_FAILED_SIGN_INS: u32 = 5;
/// Espera, en milisegundos, al llegar al máximo de intentos fallidos.
pub const SIGN_IN_LOCKOUT_MS: u64 = 30_000;

/// Cuenta los inicios de sesión fallidos de este dispositivo y pide una
/// espera al llegar al máximo. Supabase limita además en el servidor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SignInThrottle {
    failures: u32,
    locked_until: u64,
}

impl SignInThrottle {
    /// `Err(segundos)` si hay que esperar antes de otro intento.
    pub fn check(&self, now_ms: u64) -> Result<(), u64> {
        if now_ms < self.locked_until {
            Err((self.locked_until - now_ms).div_ceil(1000))
        } else {
            Ok(())
        }
    }

    /// Registra un intento con correo o contraseña incorrectos.
    pub fn record_failure(&mut self, now_ms: u64) {
        self.failures += 1;
        if self.failures >= MAX_FAILED_SIGN_INS {
            self.failures = 0;
            self.locked_until = now_ms + SIGN_IN_LOCKOUT_MS;
        }
    }

    /// Un inicio correcto borra la cuenta.
    pub fn record_success(&mut self) {
        *self = Self::default();
    }
}

/// Si el error significa correo o contraseña incorrectos. Solo esos cuentan
/// como intento fallido; un error de red no.
pub fn is_wrong_credentials(error: &SupabaseError) -> bool {
    matches!(
        error,
        SupabaseError::Api { code: Some(code), .. } if code == "invalid_credentials"
    )
}

/// Mensaje para cuando hay que esperar `seconds` segundos.
pub fn lockout_message(seconds: u64, lang: Lang) -> String {
    if lang == Lang::Es {
        format!("Demasiados intentos fallidos. Espera {seconds} s e inténtalo de nuevo.")
    } else {
        format!("Too many failed attempts. Wait {seconds} s and try again.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api_error(code: Option<&str>) -> SupabaseError {
        SupabaseError::Api {
            status: 400,
            code: code.map(str::to_owned),
            message: String::new(),
        }
    }

    #[test]
    fn espera_tras_cinco_fallos() {
        let mut throttle = SignInThrottle::default();
        for _ in 0..4 {
            throttle.record_failure(1_000);
            assert_eq!(throttle.check(1_000), Ok(()));
        }
        throttle.record_failure(1_000);
        assert_eq!(throttle.check(1_000), Err(30));
        assert_eq!(throttle.check(30_500), Err(1));
        assert_eq!(throttle.check(31_000), Ok(()));
    }

    #[test]
    fn un_acierto_reinicia_la_cuenta() {
        let mut throttle = SignInThrottle::default();
        for _ in 0..4 {
            throttle.record_failure(0);
        }
        throttle.record_success();
        throttle.record_failure(0);
        assert_eq!(throttle.check(0), Ok(()));
    }

    #[test]
    fn solo_cuentan_credenciales_incorrectas() {
        assert!(is_wrong_credentials(&api_error(Some(
            "invalid_credentials"
        ))));
        assert!(!is_wrong_credentials(&api_error(Some(
            "email_not_confirmed"
        ))));
        assert!(!is_wrong_credentials(&api_error(None)));
        assert!(!is_wrong_credentials(&SupabaseError::NotSignedIn));
    }

    #[test]
    fn mensaje_en_los_dos_idiomas() {
        assert!(lockout_message(30, Lang::Es).contains("30 s"));
        assert!(lockout_message(7, Lang::En).contains("7 s"));
    }
}
