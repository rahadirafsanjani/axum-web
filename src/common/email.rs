use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use super::config::Config;

pub async fn send_receipt(config: &Config, to: &str, order_id: &str) -> Result<(), String> {
    let email = Message::builder()
        .from(config.receipt_from.parse().map_err(|e| format!("{}", e))?)
        .to(to.parse().map_err(|e| format!("{}", e))?)
        .subject(format!("Order Confirmation #{}", order_id))
        .body(format!("Thank you for your order!\n\nOrder #: {}\n\nYour coffee is being prepared.", order_id))
        .map_err(|e| format!("{}", e))?;

    let creds = Credentials::new(
        config.smtp_username.clone().unwrap_or_default(),
        config.smtp_password.clone().unwrap_or_default(),
    );

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.smtp_host)
        .map_err(|e| format!("{}", e))?
        .port(config.smtp_port)
        .credentials(creds)
        .build();

    mailer.send(email).await.map_err(|e| format!("{}", e))?;
    Ok(())
}
