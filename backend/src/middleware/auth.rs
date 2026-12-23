use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
};
use axum_extra::extract::cookie::CookieJar;
use chrono::{DateTime, Utc};
use sqlx::FromRow;
use std::str::FromStr;
use uuid::Uuid;

use crate::{
    domain::types::Role,
    error::ApiError,
    security::session::{hash_token, SESSION_COOKIE},
    state::AppState,
};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub session_id: Uuid,
    pub csrf_token: String,
    pub id: Uuid,
    pub username: String,
    pub name: String,
    pub role: Role,
    pub is_active: bool,
    pub must_change_password: bool,
}

#[derive(Debug, FromRow)]
struct SessionUserRow {
    session_id: Uuid,
    csrf_token: String,
    expires_at: DateTime<Utc>,
    user_id: Uuid,
    username: String,
    name: String,
    role: String,
    is_active: bool,
    must_change_password: bool,
}

impl<S> FromRequestParts<S> for AuthUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app = AppState::from_ref(state);
        let jar = CookieJar::from_headers(&parts.headers);
        let raw_token = jar
            .get(SESSION_COOKIE)
            .map(|c| c.value().to_string())
            .filter(|v| v.len() == 64)
            .ok_or_else(|| ApiError::unauthorized("Silakan login terlebih dahulu."))?;

        let token_hash = hash_token(&raw_token);
        let row: Option<SessionUserRow> = sqlx::query_as(
            r#"
            SELECT s.id AS session_id, s.csrf_token, s.expires_at,
                   u.id AS user_id, u.username, u.name, u.role, u.is_active, u.must_change_password
            FROM sessions s
            JOIN users u ON u.id = s.user_id
            WHERE s.token_hash = $1
            "#,
        )
        .bind(&token_hash)
        .fetch_optional(&app.pool)
        .await?;

        let Some(row) = row else {
            return Err(ApiError::unauthorized("Sesi login tidak valid."));
        };

        if row.expires_at <= Utc::now() || !row.is_active {
            let _ = sqlx::query("DELETE FROM sessions WHERE id = $1")
                .bind(row.session_id)
                .execute(&app.pool)
                .await;
            return Err(ApiError::unauthorized(
                "Sesi berakhir atau akun tidak aktif. Silakan login kembali.",
            ));
        }

        let role = Role::from_str(&row.role)
            .map_err(|_| ApiError::unauthorized("Role akun tidak dikenali."))?;

        // Enforce forced password change across all API endpoints except auth/me, logout, change-password.
        // Axum strips the `/api/v1` prefix inside nested routers.
        let path = parts.uri.path();
        let allowed_during_force_change = matches!(
            path,
            "/api/v1/auth/me"
                | "/api/v1/auth/logout"
                | "/api/v1/auth/change-password"
                | "/auth/me"
                | "/auth/logout"
                | "/auth/change-password"
        );
        if row.must_change_password && !allowed_during_force_change {
            return Err(ApiError::forbidden(
                "PASSWORD_CHANGE_REQUIRED",
                "Anda wajib mengganti password awal/reset sebelum mengakses fitur lain.",
            ));
        }

        Ok(AuthUser {
            session_id: row.session_id,
            csrf_token: row.csrf_token,
            id: row.user_id,
            username: row.username,
            name: row.name,
            role,
            is_active: row.is_active,
            must_change_password: row.must_change_password,
        })
    }
}

pub fn require_staff(user: &AuthUser) -> Result<(), ApiError> {
    if !user.role.is_staff() {
        return Err(ApiError::forbidden(
            "FORBIDDEN",
            "Hanya admin atau superadmin yang dapat mengakses fitur ini.",
        ));
    }
    Ok(())
}

pub fn require_superadmin(user: &AuthUser) -> Result<(), ApiError> {
    if !user.role.is_superadmin() {
        return Err(ApiError::forbidden(
            "FORBIDDEN",
            "Hanya superadmin yang dapat mengakses fitur ini.",
        ));
    }
    Ok(())
}

pub fn client_ip(headers: &axum::http::HeaderMap, trust_proxy: bool) -> String {
    if trust_proxy {
        if let Some(xff) = headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            return xff.chars().take(64).collect();
        }
    }
    "local".to_string()
}
