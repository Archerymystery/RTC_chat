use crate::types::{Algorithm, DisplayNameError, KeyError, PasswordError, UsernameError};
use once_cell::sync::Lazy;
use regex::Regex;
use rsa::{RsaPublicKey, pkcs8::DecodePublicKey, traits::PublicKeyParts};
use std::char;
static EMAIL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap());

pub fn is_email(s: &str) -> bool {
    EMAIL_RE.is_match(s)
}
pub fn validate_password(password: &str) -> Result<(), Vec<PasswordError>> {
    let mut errors: Vec<PasswordError> = Vec::new();
    const MIN_LENGTH: usize = 8;

    let char_count = password.chars().count();
    if char_count < MIN_LENGTH {
        errors.push(PasswordError::TooShort {
            min: MIN_LENGTH,
            actual: char_count,
        });
    }

    let mut has_uppercase = false;
    let mut has_lowercase = false;
    let mut has_digit = false;
    let mut has_special = false;
    for ch in password.chars() {
        if ch.is_uppercase() {
            has_uppercase = true;
        } else if ch.is_lowercase() {
            has_lowercase = true;
        } else if ch.is_ascii_digit() {
            has_digit = true;
        } else if ch.is_ascii_punctuation() || !ch.is_alphanumeric() {
            has_special = true;
        }
    }

    if !has_uppercase {
        errors.push(PasswordError::MissingUppercase);
    }
    if !has_lowercase {
        errors.push(PasswordError::MissingLowercase);
    }
    if !has_digit {
        errors.push(PasswordError::MissingDigit);
    }
    if !has_special {
        errors.push(PasswordError::MissingSpecialChar);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
pub fn validate_username(username: &str) -> Result<(), Vec<UsernameError>> {
    let mut errors: Vec<UsernameError> = Vec::new();
    const MIN_LENGTH: usize = 3;
    const MAX_LENGTH: usize = 50;
    let char_count = username.chars().count();
    if char_count < MIN_LENGTH {
        errors.push(UsernameError::TooShort {
            min: MIN_LENGTH,
            actual: char_count,
        });
    } else if char_count > MAX_LENGTH {
        errors.push(UsernameError::TooLong {
            max: MAX_LENGTH,
            actual: char_count,
        });
    }
    let invalid_chars: Vec<char> = username
        .chars()
        .filter(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
        .collect();

    if !invalid_chars.is_empty() {
        errors.push(UsernameError::ProhibitedCharacters {
            chars: invalid_chars,
        });
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
pub fn validate_display_name(display_name: &str) -> Result<(), Vec<DisplayNameError>> {
    let mut errors: Vec<DisplayNameError> = Vec::new();
    const MIN_LENGTH: usize = 3;
    const MAX_LENGTH: usize = 50;
    let char_count = display_name.chars().count();
    if char_count < MIN_LENGTH {
        errors.push(DisplayNameError::TooShort {
            min: MIN_LENGTH,
            actual: char_count,
        });
    } else if char_count > MAX_LENGTH {
        errors.push(DisplayNameError::TooLong {
            max: MAX_LENGTH,
            actual: char_count,
        });
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
pub fn validate_pub_key(pub_key: &str, algorithm: &Algorithm) -> Result<(), KeyError> {
    match algorithm {
        Algorithm::Rsa1024 | Algorithm::Rsa2048 | Algorithm::Rsa4096 => {
            let key =
                RsaPublicKey::from_public_key_pem(pub_key).map_err(|_| KeyError::InvalidPem)?;

            let bits = key.size() * 8;
            let expected = match algorithm {
                Algorithm::Rsa1024 => 1024,
                Algorithm::Rsa2048 => 2048,
                Algorithm::Rsa4096 => 4096,
                _ => unreachable!(),
            };

            if bits != expected {
                return Err(KeyError::WrongKeySize {
                    expected,
                    actual: bits,
                });
            }

            Ok(())
        }
    }
}
