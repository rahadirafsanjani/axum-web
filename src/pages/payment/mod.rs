use app::AppState;
use axum::extract::{Query, State};
use axum::response::{Html, Redirect};
use axum::{routing::get, Form, Router};
use serde::Deserialize;

use crate::common::errors::{AppError, AppResult};
use crate::common::models::Order;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/payment", get(payment_page))
        .route("/payment/confirm", get(confirm_payment))
}

#[derive(Deserialize)]
struct PaymentQuery {
    order_id: String,
}

async fn payment_page(
    State(state): State<AppState>,
    Query(query): Query<PaymentQuery>,
) -> AppResult<Html<String>> {
    let r = state.db.r_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    let order: Option<Order> = r.get().primary(&query.order_id).map_err(|e| AppError::Database(e.to_string()))?;
    let order = order.ok_or_else(|| AppError::NotFound("Order not found".into()))?;

    // Create Stripe payment intent
    let (payment_id, client_secret) = state
        .stripe
        .create_payment_intent(order.total_cents, "usd")
        .await
        .map_err(|e| AppError::Payment(e))?;

    // Save payment ID to order
    let rw = state.db.rw_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    let mut order = order;
    order.payment_id = Some(payment_id.clone());
    rw.insert(&order).map_err(|e| AppError::Database(e.to_string()))?;
    rw.commit().map_err(|e| AppError::Database(e.to_string()))?;

    let html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Payment - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script><script src="https://js.stripe.com/v3/"></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Payment</h1><p>Order #{} — <strong>${:.2}</strong></p><form action="/payment/confirm" method="get"><input type="hidden" name="payment_intent_id" value="{}"><input type="hidden" name="order_id" value="{}"><button type="submit" class="btn btn-primary">Confirm Payment</button></form><p class="text-muted">Test mode: Click confirm to simulate payment.</p></main></body></html>"#,
        &order.id[..8],
        order.total_cents as f64 / 100.0,
        payment_id,
        query.order_id,
    );

    Ok(Html(html))
}

#[derive(Deserialize)]
struct ConfirmQuery {
    payment_intent_id: String,
    order_id: String,
}

async fn confirm_payment(
    State(state): State<AppState>,
    Query(query): Query<ConfirmQuery>,
) -> AppResult<Redirect> {
    let confirmed = state
        .stripe
        .confirm_payment(&query.payment_intent_id)
        .await
        .map_err(|e| AppError::Payment(e))?;

    if confirmed {
        // Send receipt email (non-blocking)
        let r = state.db.r_transaction().map_err(|e| AppError::Database(e.to_string()))?;
        let order: Option<Order> = r.get().primary(&query.order_id).map_err(|e| AppError::Database(e.to_string()))?;
        drop(r);

        if let Some(order) = order {
            let config = state.config.clone();
            let email = order.email.clone();
            let oid = order.id.clone();
            tokio::spawn(async move {
                if let Err(e) = crate::common::email::send_receipt(&config, &email, &oid).await {
                    tracing::error!("Failed to send receipt email: {}", e);
                }
            });
        }

        Ok(Redirect::to(&format!("/order/confirmation/{}", query.order_id)))
    } else {
        Err(AppError::Payment("Payment was not successful".into()))
    }
}
