use app::AppState;
use axum::extract::{Query, State};
use axum::response::{Html, Redirect};
use axum::{routing::get, Form, Router};
use serde::Deserialize;

use crate::common::errors::{AppError, AppResult};
use crate::common::models::{Order, User};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/account", get(account_page))
        .route("/account/register", get(register_page))
        .route("/account/register", get(register_submit))
        .route("/account/login", get(login_page))
        .route("/account/login", get(login_submit))
        .route("/account/logout", get(logout))
        .route("/account/update", get(update_profile))
}

async fn account_page() -> Html<&'static str> {
    Html(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Account - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Account</h1><p><a href="/account/login">Log in</a> or <a href="/account/register">Create an account</a></p></main></body></html>"#,
    )
}

// ---- Register ----

async fn register_page() -> Html<&'static str> {
    Html(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Register - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Create an Account</h1><form action="/account/register" method="get"><label for="name">Name</label><input type="text" id="name" name="name" required><label for="email">Email</label><input type="email" id="email" name="email" required><label for="password">Password</label><input type="password" id="password" name="password" required minlength="6"><button type="submit" class="btn btn-primary">Register</button></form><p>Already have an account? <a href="/account/login">Log in</a></p></main></body></html>"#,
    )
}

#[derive(Deserialize)]
struct RegisterForm {
    name: String,
    email: String,
    password: String,
}

async fn register_submit(
    State(state): State<AppState>,
    Form(form): Form<RegisterForm>,
) -> AppResult<Redirect> {
    if form.name.is_empty() || form.email.is_empty() || form.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Name required, valid email required, password must be at least 6 characters".into(),
        ));
    }

    let password_hash = argon2::password_hash::PasswordHash::new(&form.password)
        .map_err(|e| AppError::Internal(format!("Hash error: {}", e)))?
        .to_string();

    let user = User {
        email: form.email.clone(),
        name: form.name,
        password_hash,
        created_at: chrono::Utc::now().timestamp(),
        updated_at: chrono::Utc::now().timestamp(),
        last_login_at: None,
    };

    let rw = state
        .db
        .rw_transaction()
        .map_err(|e| AppError::Database(e.to_string()))?;
    rw.insert(&user)
        .map_err(|e| AppError::Database(e.to_string()))?;
    rw.commit()
        .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(Redirect::to("/account"))
}

// ---- Login ----

async fn login_page() -> Html<&'static str> {
    Html(
        r#"<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Login - Brew & Bean</title><link rel="stylesheet" href="/assets/css/style.css"><script src="https://unpkg.com/htmx.org@2.0.4" defer></script></head><body><header class="header"><nav class="container nav"><a href="/" class="logo">Brew & Bean</a><div class="nav-links"><a href="/store">Store</a><a href="/order/cart">Cart</a><a href="/history">History</a><a href="/account">Account</a></div></nav></header><main class="container"><h1>Log In</h1><form action="/account/login" method="get"><label for="email">Email</label><input type="email" id="email" name="email" required><label for="password">Password</label><input type="password" id="password" name="password" required><button type="submit" class="btn btn-primary">Log In</button></form><p>Don't have an account? <a href="/account/register">Register</a></p></main></body></html>"#,
    )
}

#[derive(Deserialize)]
struct LoginForm {
    email: String,
    password: String,
}

async fn login_submit(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> AppResult<Redirect> {
    let r = state
        .db
        .r_transaction()
        .map_err(|e| AppError::Database(e.to_string()))?;
    let user: Option<User> = r
        .get()
        .primary(&form.email)
        .map_err(|e| AppError::Database(e.to_string()))?;
    let user = user.ok_or_else(|| AppError::Unauthorized("Invalid credentials".into()))?;

    let hash = argon2::password_hash::PasswordHash::new(&user.password_hash)
        .map_err(|_| AppError::Internal("Invalid hash".into()))?;

    argon2::Argon2::default()
        .verify_password(
            form.password.as_bytes(),
            &hash,
        )
        .map_err(|_| AppError::Unauthorized("Invalid credentials".into()))?;

    Ok(Redirect::to("/account"))
}

async fn logout() -> Redirect {
    Redirect::to("/")
}

#[derive(Deserialize)]
struct UpdateProfileForm {
    name: String,
}

async fn update_profile(
    State(state): State<AppState>,
    Form(form): Form<UpdateProfileForm>,
) -> AppResult<Redirect> {
    // Simplified: no session-based user lookup yet
    let _ = &state.db;
    let _ = form;
    Ok(Redirect::to("/account"))
}
