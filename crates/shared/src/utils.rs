use once_cell::sync::Lazy;
use regex::Regex;

use crate::types::PasswordError;

static EMAIL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap());

pub fn is_email(s: &str) -> bool {
    EMAIL_RE.is_match(s)
}
pub fn validate_password(password: &str) -> Result<(), Vec<PasswordError>> {
    let mut errors = Vec::new();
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
