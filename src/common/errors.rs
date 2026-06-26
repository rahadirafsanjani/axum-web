use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

#[derive(Debug)]
pub enum AppError {
    NotFound(String),
    BadRequest(String),
    Unauthorized(String),
    Internal(String),
    Database(String),
    Payment(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg.clone()),
            AppError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong".into(),
                )
            }
            AppError::Database(msg) => {
                tracing::error!("Database error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong".into())
            }
            AppError::Payment(msg) => {
                tracing::error!("Payment error: {}", msg);
                (
                    StatusCode::BAD_GATEWAY,
                    "Payment processing failed".into(),
                )
            }
        };
        let body = format!(
            r#"<!doctype html><html><head><title>Error</title><link rel="stylesheet" href="/assets/css/style.css"></head>
            <body><main class="container"><h1>Error</h1><p>{}</p><a href="/">Go home</a></main></body></html>"#,
            message
        );
        (status, Html(body)).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
