use crate::error::{Error, Result};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Address, Message, SmtpTransport, Transport};
use tracing::{error, warn};

pub async fn send_code(mailer: &SmtpTransport, email: &str, code: &str) -> Result<()> {
    let smtp_user = std::env::var("SMTP_USER").map_err(|_| Error::Config("SMTP_USER not set"))?;

    let email = Message::builder()
        .from(smtp_user.parse().map_err(|e| {
            error!(err = ?e, "Failed to parse SMTP_USER as email address");
            Error::Email
        })?)
        .to(email.parse().map_err(|e| {
            warn!(err = ?e, "Failed to parse recipient email");
            Error::Email
        })?)
        .subject("Confirmation code")
        .body(String::from(code))
        .map_err(|e| {
            error!(err = ?e, "Failed to build email message");
            Error::Email
        })?;

    mailer.send(&email).map_err(|e| {
        error!(err = ?e, "Failed to send email");
        Error::Email
    })?;

    Ok(())
}

pub async fn smtp_init() -> Result<SmtpTransport> {
    let smtp_user = std::env::var("SMTP_USER").map_err(|_| Error::Config("SMTP_USER not set"))?;
    let smtp_password =
        std::env::var("SMTP_PASSWORD").map_err(|_| Error::Config("SMTP_PASSWORD not set"))?;
    let smtp_port = std::env::var("SMTP_PORT")
        .map_err(|_| Error::Config("SMTP_PORT not set"))?
        .parse::<u16>()
        .map_err(|_| Error::Config("SMTP_PORT must be a valid port number"))?;
    let smtp_host = std::env::var("SMTP_HOST").map_err(|_| Error::Config("SMTP_HOST not set"))?;

    let creds = Credentials::new(smtp_user, smtp_password);
    let mailer = SmtpTransport::starttls_relay(&smtp_host)
        .map_err(|e| {
            error!(err = ?e, "Failed to create SMTP transport");
            Error::Email
        })?
        .port(smtp_port)
        .credentials(creds)
        .build();

    Ok(mailer)
}
