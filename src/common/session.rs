use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::Redirect;
use axum::RequestPartsExt;
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;

use super::errors::AppError;
use super::models::User;

const SESSION_COOKIE: &str = "session_token";
const USER_EMAIL_KEY: &str = "user_email";

pub struct GuestSession {
    pub token: String,
}

pub struct AuthSession {
    pub user_email: String,
}

impl<S> FromRequestParts<S> for GuestSession
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_request_parts(parts, &())
            .await
            .map_err(|_| (StatusCode::BAD_REQUEST, "invalid cookies"))?;
        let token = jar
            .get(SESSION_COOKIE)
            .map(|c| c.value().to_string())
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        Ok(GuestSession { token })
    }
}
