use axum::{
    extract::{Request, State},
    http::{header, Method},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::cookie::CookieJar;
use subtle::ConstantTimeEq;

use crate::{error::ApiError, security::session::CSRF_COOKIE, state::AppState};

pub const CSRF_HEADER: &str = "x-csrf-token";

/// Defense-in-depth CSRF check:
/// 1) On state-changing methods, verify Origin matches ALLOWED_ORIGINS (or Host header when unconfigured).
/// 2) For authenticated endpoints (non-login), require constant-time match between `sch_csrf` cookie and `x-csrf-token` header.
pub async fn csrf_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let method = req.method();
    if matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return Ok(next.run(req).await);
    }

    let path = req.uri().path().to_string();
    if let Some(origin) = req
        .headers()
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
    {
        let origin_norm = origin.trim().trim_end_matches('/').to_lowercase();
        let allowed = if !state.config.allowed_origins.is_empty() {
            state
                .config
                .allowed_origins
                .iter()
                .any(|o| o == &origin_norm)
        } else if let Some(host) = req
            .headers()
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
        {
            let host_lower = host.trim().to_lowercase();
            origin_norm == format!("https://{host_lower}")
                || origin_norm == format!("http://{host_lower}")
        } else {
            false
        };
        if !allowed {
            return Err(ApiError::forbidden(
                "CSRF_ORIGIN_DENIED",
                "Origin permintaan tidak diizinkan.",
            ));
        }
    }

    // Login endpoint issues a fresh CSRF token after authenticating.
    // Axum strips the `/api/v1` prefix inside nested route layers.
    if path == "/api/v1/auth/login" || path == "/auth/login" {
        return Ok(next.run(req).await);
    }

    let jar = CookieJar::from_headers(req.headers());
    let Some(cookie_val) = jar.get(CSRF_COOKIE).map(|c| c.value().to_string()) else {
        return Err(ApiError::forbidden(
            "CSRF_MISSING",
            "Token keamanan CSRF tidak ditemukan.",
        ));
    };
    let Some(header_val) = req.headers().get(CSRF_HEADER).and_then(|v| v.to_str().ok()) else {
        return Err(ApiError::forbidden(
            "CSRF_MISSING",
            "Header keamanan X-CSRF-Token wajib dikirim.",
        ));
    };

    if cookie_val.len() != header_val.len()
        || !bool::from(cookie_val.as_bytes().ct_eq(header_val.as_bytes()))
    {
        return Err(ApiError::forbidden(
            "CSRF_INVALID",
            "Token keamanan CSRF tidak cocok.",
        ));
    }

    Ok(next.run(req).await)
}
