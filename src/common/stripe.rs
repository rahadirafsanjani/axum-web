use async_stripe::client::Client;
use async_stripe::payment_intent::{PaymentIntent, PaymentIntentCreateParams};
use async_stripe::types::PaymentIntentStatus;

pub struct StripeClient {
    client: Client,
}

impl StripeClient {
    pub fn new(secret_key: &str) -> Self {
        Self {
            client: Client::new(secret_key),
        }
    }

    pub async fn create_payment_intent(
        &self,
        amount_cents: u32,
        currency: &str,
    ) -> Result<(String, String), String> {
        let mut params = PaymentIntentCreateParams::new();
        params.amount = Some(amount_cents as i64);
        params.currency = Some(currency);
        params.automatic_payment_methods = Some(async_stripe::payment_intent::AutomaticPaymentMethods {
            enabled: true,
            ..Default::default()
        });

        let intent = PaymentIntent::create(&self.client, params)
            .await
            .map_err(|e| format!("Stripe error: {}", e))?;

        let id = intent.id.as_ref().map(|i| i.to_string()).unwrap_or_default();
        let client_secret = intent
            .client_secret
            .clone()
            .unwrap_or_default();

        Ok((id, client_secret))
    }

    pub async fn confirm_payment(&self, payment_intent_id: &str) -> Result<bool, String> {
        let intent = PaymentIntent::retrieve(&self.client, payment_intent_id, &[])
            .await
            .map_err(|e| format!("Stripe error: {}", e))?;

        Ok(intent.status == PaymentIntentStatus::Succeeded)
    }
}
