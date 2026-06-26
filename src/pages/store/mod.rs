use app::AppState;
use axum::extract::{Path, Query, State};
use axum::response::Html;
use axum::{routing::get, Router};
use serde::Deserialize;

use crate::common::errors::AppResult;
use crate::common::models::Product;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/store", get(store_page))
        .route("/store/{product_id}", get(product_detail))
}

#[derive(Deserialize)]
pub struct StoreQuery {
    category: Option<String>,
    q: Option<String>,
}

async fn store_page(
    State(state): State<AppState>,
    Query(query): Query<StoreQuery>,
) -> AppResult<Html<String>> {
    let r = state.db.r_transaction().map_err(|e| crate::common::errors::AppError::Database(e.to_string()))?;
    let mut products: Vec<Product> = r.scan().primary().all().map_err(|e| crate::common::errors::AppError::Database(e.to_string()))?;

    if let Some(ref cat) = query.category {
        products.retain(|p| p.category == *cat);
    }
    if let Some(ref q) = query.q {
        let q_lower = q.to_lowercase();
        products.retain(|p| p.name.to_lowercase().contains(&q_lower) || p.description.to_lowercase().contains(&q_lower));
    }

    let mut html = String::from(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Store - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Our Coffee</h1><div class="filters"><a href="/store" class="btn btn-small">All</a><a href="/store?category=single-origin" class="btn btn-small">Single Origin</a><a href="/store?category=blend" class="btn btn-small">Blends</a><a href="/store?category=equipment" class="btn btn-small">Equipment</a></div><div class="product-grid">"#,
    );

    for product in &products {
        html.push_str(&format!(
            r#"<div class="product-card"><a href="/store/{}"><img src="{}" alt="{}"><h3>{}</h3><p class="price">${:.2}</p><p class="category">{}</p></a><button class="btn btn-primary btn-small" hx-post="/order/cart/add" hx-vals='{{"product_id":"{}","quantity":1}}' hx-target="#cart-count">Add to Cart</button></div>"#,
            product.id,
            product.image_url.as_deref().unwrap_or("https://placehold.co/300x200?text=Coffee"),
            product.name,
            product.name,
            product.price_cents as f64 / 100.0,
            product.category,
            product.id,
        ));
    }

    html.push_str("</div></main></body></html>");
    Ok(Html(html))
}

async fn product_detail(
    State(state): State<AppState>,
    Path(product_id): Path<String>,
) -> AppResult<Html<String>> {
    let r = state.db.r_transaction().map_err(|e| crate::common::errors::AppError::Database(e.to_string()))?;
    let product: Option<Product> = r.get().primary(product_id.as_str()).map_err(|e| crate::common::errors::AppError::Database(e.to_string()))?;
    let product = product.ok_or_else(|| crate::common::errors::AppError::NotFound("Product not found".into()))?;

    let html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>{} - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container product-detail"><div class="product-image"><img src="{}" alt="{}"></div><div class="product-info"><h1>{}</h1><p class="price">${:.2}</p><p class="category">{}</p><p>{}</p><p class="stock">{}</p><button class="btn btn-primary" hx-post="/order/cart/add" hx-vals='{{"product_id":"{}","quantity":1}}' hx-target="#cart-count">Add to Cart</button><a href="/store" class="btn">Back to Store</a></div></main></body></html>"#,
        product.name,
        product.image_url.as_deref().unwrap_or("https://placehold.co/600x400?text=Coffee"),
        product.name,
        product.name,
        product.price_cents as f64 / 100.0,
        product.category,
        product.description,
        if product.available { "In Stock" } else { "Out of Stock" },
        product.id,
    );

    Ok(Html(html))
}
