use app::AppState;
use axum::extract::{Path, State};
use axum::response::{Html, Redirect};
use axum::{routing::get, Form, Router};
use serde::Deserialize;
use axum_extra::extract::cookie::{Cookie, CookieJar};

use crate::common::errors::{AppError, AppResult};
use crate::common::models::{Cart, CartItem, Order, OrderItem, Product};
use crate::common::session::GuestSession;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/order/cart", get(cart_page))
        .route("/order/cart/add", get(add_to_cart))
        .route("/order/cart/update", get(update_cart))
        .route("/order/cart/remove", get(remove_cart_item))
        .route("/order/checkout", get(checkout_page))
        .route("/order/place", get(place_order))
        .route("/order/confirmation/{order_id}", get(confirmation_page))
}

async fn get_or_create_cart(db: &crate::common::db::Db, token: &str) -> AppResult<Cart> {
    let r = db.r_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    let existing: Option<Cart> = r.get().primary(token).map_err(|e| AppError::Database(e.to_string()))?;
    drop(r);

    if let Some(cart) = existing {
        Ok(cart)
    } else {
        Ok(Cart::new(token.to_string()))
    }
}

async fn save_cart(db: &crate::common::db::Db, cart: &Cart) -> AppResult<()> {
    let rw = db.rw_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    rw.insert(cart.clone()).map_err(|e| AppError::Database(e.to_string()))?;
    rw.commit().map_err(|e| AppError::Database(e.to_string()))?;
    Ok(())
}

async fn cart_page(
    State(state): State<AppState>,
    jar: CookieJar,
    session: GuestSession,
) -> AppResult<(CookieJar, Html<String>)> {
    let jar = jar.add(Cookie::new("session_token", &session.token));
    let cart = get_or_create_cart(&state.db, &session.token).await?;

    let mut html = String::from(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Cart - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart <span id="cart-count"></span></a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Your Cart</h1>"#,
    );

    if cart.items.is_empty() {
        html.push_str("<p>Your cart is empty.</p><a href=\"/store\" class=\"btn btn-primary\">Browse Products</a>");
    } else {
        html.push_str("<div class=\"cart-items\">");
        for item in &cart.items {
            html.push_str(&format!(
                r#"<div class="cart-item"><div><h3>{}</h3><p>${:.2} × {}</p></div><div class="cart-item-actions"><span class="item-total">${:.2}</span><button class="btn btn-small btn-danger" hx-post="/order/cart/remove" hx-vals='{{"product_id":"{}"}}' hx-target="closest .cart-item" hx-swap="outerHTML">Remove</button></div></div>"#,
                item.product_name,
                item.unit_price_cents as f64 / 100.0,
                item.quantity,
                (item.unit_price_cents * item.quantity) as f64 / 100.0,
                item.product_id,
            ));
        }
        html.push_str("</div>");
        html.push_str(&format!(
            r#"<div class="cart-total"><strong>Total: ${:.2}</strong></div><a href="/order/checkout" class="btn btn-primary">Proceed to Checkout</a>"#,
            cart.total_cents() as f64 / 100.0,
        ));
    }

    html.push_str("</main></body></html>");
    Ok((jar, Html(html)))
}

#[derive(Deserialize)]
struct AddToCartForm {
    product_id: String,
    quantity: u32,
}

async fn add_to_cart(
    State(state): State<AppState>,
    jar: CookieJar,
    session: GuestSession,
    Form(form): Form<AddToCartForm>,
) -> AppResult<(CookieJar, Html<String>)> {
    let jar = jar.add(Cookie::new("session_token", &session.token));
    let r = state.db.r_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    let product: Option<Product> = r.get().primary(&form.product_id).map_err(|e| AppError::Database(e.to_string()))?;
    let product = product.ok_or_else(|| AppError::NotFound("Product not found".into()))?;
    drop(r);

    let mut cart = get_or_create_cart(&state.db, &session.token).await?;

    if let Some(existing) = cart.items.iter_mut().find(|i| i.product_id == form.product_id) {
        existing.quantity += form.quantity;
    } else {
        cart.items.push(CartItem {
            product_id: product.id.clone(),
            product_name: product.name.clone(),
            quantity: form.quantity,
            unit_price_cents: product.price_cents,
        });
    }

    cart.updated_at = chrono::Utc::now().timestamp();
    save_cart(&state.db, &cart).await?;

    Ok((jar, Html(format!("<span id=\"cart-count\">({})</span>", cart.items.len()))))
}

#[derive(Deserialize)]
struct UpdateCartForm {
    product_id: String,
    quantity: u32,
}

async fn update_cart(
    State(state): State<AppState>,
    jar: CookieJar,
    session: GuestSession,
    Form(form): Form<UpdateCartForm>,
) -> AppResult<(CookieJar, Html<String>)> {
    let jar = jar.add(Cookie::new("session_token", &session.token));
    let mut cart = get_or_create_cart(&state.db, &session.token).await?;

    if let Some(item) = cart.items.iter_mut().find(|i| i.product_id == form.product_id) {
        item.quantity = form.quantity;
    }

    cart.updated_at = chrono::Utc::now().timestamp();
    save_cart(&state.db, &cart).await?;

    Ok((jar, Html("Updated".into())))
}

#[derive(Deserialize)]
struct RemoveFromCartForm {
    product_id: String,
}

async fn remove_cart_item(
    State(state): State<AppState>,
    jar: CookieJar,
    session: GuestSession,
    Form(form): Form<RemoveFromCartForm>,
) -> AppResult<(CookieJar, Html<String>)> {
    let jar = jar.add(Cookie::new("session_token", &session.token));
    let mut cart = get_or_create_cart(&state.db, &session.token).await?;
    cart.items.retain(|i| i.product_id != form.product_id);
    cart.updated_at = chrono::Utc::now().timestamp();
    save_cart(&state.db, &cart).await?;

    if cart.items.is_empty() {
        Ok((jar, Html("<p>Your cart is empty.</p><a href=\"/store\" class=\"btn btn-primary\">Browse Products</a>".into())))
    } else {
        Ok((jar, Html("".into())))
    }
}

#[derive(Deserialize)]
struct CheckoutForm {
    email: String,
}

async fn checkout_page(
    State(state): State<AppState>,
    jar: CookieJar,
    session: GuestSession,
) -> AppResult<(CookieJar, Html<String>)> {
    let jar = jar.add(Cookie::new("session_token", &session.token));
    let cart = get_or_create_cart(&state.db, &session.token).await?;

    let html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Checkout - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Checkout</h1><div class="order-summary"><h2>Order Summary</h2>{}</div><p><strong>Total: ${:.2}</strong></p><form action="/order/place" method="get"><label for="email">Email (for receipt)</label><input type="email" id="email" name="email" required placeholder="you@example.com"><button type="submit" class="btn btn-primary">Place Order</button></form></main></body></html>"#,
        cart.items.iter().map(|i| format!("<p>{} × ${:.2}</p>", i.product_name, i.unit_price_cents as f64 / 100.0)).collect::<Vec<_>>().join(""),
        cart.total_cents() as f64 / 100.0,
    );

    Ok((jar, Html(html)))
}

async fn place_order(
    State(state): State<AppState>,
    jar: CookieJar,
    session: GuestSession,
    axum::extract::Query(form): axum::extract::Query<CheckoutForm>,
) -> AppResult<(CookieJar, Redirect)> {
    let jar = jar.add(Cookie::new("session_token", &session.token));

    if !form.email.contains('@') {
        return Err(AppError::BadRequest("Invalid email address".into()));
    }

    let cart = get_or_create_cart(&state.db, &session.token).await?;
    if cart.items.is_empty() {
        return Err(AppError::BadRequest("Cart is empty".into()));
    }

    let order_items: Vec<OrderItem> = cart
        .items
        .iter()
        .map(|i| OrderItem {
            product_id: i.product_id.clone(),
            product_name: i.product_name.clone(),
            quantity: i.quantity,
            unit_price_cents: i.unit_price_cents,
        })
        .collect();

    let order = Order::new(form.email.clone(), order_items, cart.total_cents());

    // Save order
    let rw = state.db.rw_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    rw.insert(&order).map_err(|e| AppError::Database(e.to_string()))?;

    // Clear cart
    let mut empty_cart = Cart::new(session.token.clone());
    empty_cart.created_at = cart.created_at;
    empty_cart.updated_at = chrono::Utc::now().timestamp();
    rw.insert(&empty_cart).map_err(|e| AppError::Database(e.to_string()))?;
    rw.commit().map_err(|e| AppError::Database(e.to_string()))?;

    // Redirect to payment
    Ok((jar, Redirect::to(&format!("/payment?order_id={}", order.id))))
}

async fn confirmation_page(
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> AppResult<Html<String>> {
    let r = state.db.r_transaction().map_err(|e| AppError::Database(e.to_string()))?;
    let order: Option<Order> = r.get().primary(&order_id).map_err(|e| AppError::Database(e.to_string()))?;
    let order = order.ok_or_else(|| AppError::NotFound("Order not found".into()))?;

    let html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Order Placed - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Order Placed!</h1><p>Thank you for your order. Your order number is <strong>#{}</strong>.</p><p>A receipt has been sent to <strong>{}</strong>.</p><div class="order-details"><h2>Order Details</h2>{}</div><p><strong>Total: ${:.2}</strong></p><p>Status: {}</p><a href="/store" class="btn btn-primary">Continue Shopping</a></main></body></html>"#,
        &order.id[..8],
        order.email,
        order.items.iter().map(|i| format!("<p>{} × {} — ${:.2}</p>", i.product_name, i.quantity, (i.unit_price_cents * i.quantity) as f64 / 100.0)).collect::<Vec<_>>().join(""),
        order.total_cents as f64 / 100.0,
        format!("{:?}", order.status),
    );

    Ok(Html(html))
}
