mod app;
mod common;
mod pages;

use app::AppState;
use axum::Router;
use std::net::SocketAddr;
use tower_http::services::ServeDir;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    dotenvy::dotenv().ok();

    let config = common::config::Config::from_env();
    let state = AppState::new(config);

    let app = Router::new()
        .merge(pages::landing::routes())
        .merge(pages::store::routes())
        .merge(pages::order::routes())
        .merge(pages::payment::routes())
        .merge(pages::history::routes())
        .merge(pages::account::routes())
        .nest_service("/assets", ServeDir::new("src/assets"))
        .with_state(state);

    let addr: SocketAddr = format!(
        "{}:{}",
        &state.config.server_host, state.config.server_port
    )
    .parse()
    .expect("Invalid server address");

    tracing::info!("Starting server on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
