use app::AppState;
use axum::extract::{Path, Query, State};
use axum::response::{Html, Redirect};
use axum::{routing::get, Router};
use serde::Deserialize;

use crate::common::errors::{AppError, AppResult};
use crate::common::models::Order;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/history", get(history_page))
        .route("/history/lookup", get(lookup_orders))
        .route("/history/{order_id}", get(order_detail))
}

async fn history_page(
    Query(query): Query<HistoryQuery>,
) -> Html<String> {
    let email = query.email.unwrap_or_default();

    if email.is_empty() {
        return Html(format!(
            r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Order History - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Order History</h1><p>Enter your email to find your past orders.</p><form action="/history/lookup" method="get"><label for="email">Email</label><input type="email" id="email" name="email" required placeholder="you@example.com"><button type="submit" class="btn btn-primary">Look Up Orders</button></form></main></body></html>"#,
        ));
    }

    Html(format!(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Order History - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Orders for {email}</h1><div id="order-results"></div><a href="/history" class="btn">Look up another email</a></main></body></html>"#,
        email = email,
    ))
}

#[derive(Deserialize)]
struct HistoryQuery {
    email: Option<String>,
}

async fn lookup_orders(
    State(state): State<AppState>,
    Query(query): Query<HistoryQuery>,
) -> AppResult<Html<String>> {
    let email = query.email.unwrap_or_default();
    if email.is_empty() {
        return Err(AppError::BadRequest("Email is required".into()));
    }

    let r = state.db.r_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    let all_orders: Vec<Order> = r.scan().primary().all().map_err(|e| AppError::Database(e.to_string()))?;
    let orders: Vec<&Order> = all_orders.iter().filter(|o| o.email == email).collect();

    let mut html = String::from(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Order Results - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Orders for "#,
    );
    html.push_str(&email);
    html.push_str("</h1>");

    if orders.is_empty() {
        html.push_str("<p>No orders found for this email.</p>");
    } else {
        html.push_str("<ul class=\"order-list\">");
        for order in orders {
            html.push_str(&format!(
                r#"<li><a href="/history/{}">Order #{} — ${:.2} — {}</a></li>"#,
                order.id,
                &order.id[..8],
                order.total_cents as f64 / 100.0,
                format!("{:?}", order.status),
            ));
        }
        html.push_str("</ul>");
    }

    html.push_str(r#"<a href="/history" class="btn">Look up another email</a></main></body></html>"#);

    Ok(Html(html))
}

async fn order_detail(
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> AppResult<Html<String>> {
    let r = state.db.r_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    let order: Option<Order> = r.get().primary(&order_id).map_err(|e| AppError::Database(e.to_string()))?;
    let order = order.ok_or_else(|| AppError::NotFound("Order not found".into()))?;

    let html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Order #{} - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Order #{}</h1><p><strong>Status:</strong> {}</p><p><strong>Email:</strong> {}</p><h2>Items</h2><ul>{}</ul><p><strong>Total: ${:.2}</strong></p><a href="/history" class="btn">Back to History</a></main></body></html>"#,
        &order.id[..8],
        &order.id[..8],
        format!("{:?}", order.status),
        order.email,
        order.items.iter().map(|i| format!("<li>{} × {} — ${:.2}</li>", i.product_name, i.quantity, (i.unit_price_cents * i.quantity) as f64 / 100.0)).collect::<Vec<_>>().join(""),
        order.total_cents as f64 / 100.0,
    );

    Ok(Html(html))
}
