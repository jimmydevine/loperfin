use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::config::SmtpConfig;
use crate::errors::AppError;

pub async fn send_reset_email(
    smtp_config: &SmtpConfig,
    to_email: &str,
    reset_link: &str,
) -> Result<(), AppError> {
    let email = Message::builder()
        .from(
            format!("{} <{}>", smtp_config.from_name, smtp_config.from_address)
                .parse()
                .map_err(|e| AppError::Internal(format!("Invalid from address: {}", e)))?,
        )
        .to(to_email
            .parse()
            .map_err(|e| AppError::Internal(format!("Invalid to address: {}", e)))?)
        .subject("Loperfin - Password Reset")
        .header(ContentType::TEXT_HTML)
        .body(format!(
            r#"<html>
<body>
<h2>Password Reset</h2>
<p>You requested a password reset for your Loperfin account.</p>
<p>Click the link below to reset your password:</p>
<p><a href="{reset_link}">{reset_link}</a></p>
<p>This link will expire in 1 hour.</p>
<p>If you did not request this reset, you can ignore this email.</p>
</body>
</html>"#
        ))
        .map_err(|e| AppError::Internal(format!("Failed to build email: {}", e)))?;

    let creds = Credentials::new(smtp_config.username.clone(), smtp_config.password.clone());

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&smtp_config.host)
        .map_err(|e| AppError::Internal(format!("Failed to create SMTP transport: {}", e)))?
        .port(smtp_config.port)
        .credentials(creds)
        .build();

    mailer.send(email).await?;
    Ok(())
}
