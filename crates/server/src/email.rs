use anyhow::{Ok, Result};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
pub async fn smtp_init() -> Result<(SmtpTransport)> {
    let smtp_user = std::env::var("SMTP_USER").expect("SMTP_USER not set");
    let smtp_password = std::env::var("SMTP_PASSWORD").expect("SMTP_USER not set");
    let smtp_port = std::env::var("SMTP_PORT")
        .expect("SMTP_PORT not set")
        .parse::<u16>()?;
    let smtp_host = std::env::var("SMTP_HOST").expect("SMTP_USER not set");
    let creds = Credentials::new(smtp_user.to_string(), smtp_password.to_string());

    let mailer = SmtpTransport::starttls_relay(&smtp_host)?
        .port(smtp_port)
        .credentials(creds)
        .build();
    Ok(mailer)
}
