use axum::{extract::State, http::HeaderMap, Json};
use axum_extra::extract::cookie::CookieJar;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use std::str::FromStr;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    domain::{
        types::Role,
        validation::{normalize_username, validate_password},
    },
    error::{ApiError, ApiResult},
    middleware::auth::{client_ip, AuthUser},
    repo::{
        audit::{log_audit, AuditEntry},
        settings::load_settings,
    },
    security::{
        password::{dummy_verify, hash_password, verify_password},
        session::{
            build_csrf_cookie, build_session_cookie, clear_cookie, generate_token, hash_token,
            CSRF_COOKIE, SESSION_COOKIE,
        },
    },
    state::AppState,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserSummary {
    pub id: Uuid,
    pub username: String,
    pub name: String,
    pub role: Role,
    pub is_active: bool,
    pub must_change_password: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub user: UserSummary,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
    pub confirm_password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MessageResponse {
    pub message: String,
}

#[derive(Debug, FromRow)]
struct LoginUserRow {
    id: Uuid,
    username: String,
    name: String,
    password_hash: String,
    role: String,
    is_active: bool,
    must_change_password: bool,
    failed_login_attempts: i32,
    locked_until: Option<DateTime<Utc>>,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login berhasil", body = AuthResponse),
        (status = 401, description = "Kredensial salah"),
        (status = 429, description = "Terlalu banyak percobaan login")
    ),
    tag = "Auth"
)]
pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> ApiResult<(CookieJar, Json<AuthResponse>)> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    let settings = load_settings(&state.pool).await?;

    // IP-level guard prevents brute force across usernames.
    if let Err(retry_after) = state
        .login_limiter
        .check_and_record(&format!("ip:{ip}"), 30, 300)
    {
        return Err(ApiError::TooManyRequests {
            message: format!(
                "Terlalu banyak percobaan login. Coba lagi dalam {retry_after} detik."
            ),
            retry_after_secs: retry_after,
        });
    }

    let username = match normalize_username(&payload.username) {
        Ok(u) => u,
        Err(_) => {
            dummy_verify(payload.password).await;
            return Err(ApiError::unauthorized("Username atau password salah."));
        }
    };

    if payload.password.is_empty() || payload.password.len() > 256 {
        return Err(ApiError::unauthorized("Username atau password salah."));
    }

    let row: Option<LoginUserRow> = sqlx::query_as(
        r#"
        SELECT id, username, name, password_hash, role, is_active, must_change_password,
               failed_login_attempts, locked_until
        FROM users
        WHERE LOWER(username) = $1
        "#,
    )
    .bind(&username)
    .fetch_optional(&state.pool)
    .await?;

    let Some(user) = row else {
        dummy_verify(payload.password).await;
        let _ = log_audit(
            &state.pool,
            AuditEntry {
                actor_id: None,
                actor_username: Some(&username),
                actor_role: None,
                action: "auth.login_failed",
                target_type: "user",
                target_id: None,
                result: "failure",
                ip_address: Some(&ip),
                metadata: json!({"reason": "unknown_user"}),
            },
        )
        .await;
        return Err(ApiError::unauthorized("Username atau password salah."));
    };

    let now = Utc::now();
    if let Some(locked_until) = user.locked_until {
        if locked_until > now {
            let secs = (locked_until - now).num_seconds().max(1) as u64;
            let _ = log_audit(
                &state.pool,
                AuditEntry {
                    actor_id: Some(user.id),
                    actor_username: Some(&user.username),
                    actor_role: Some(&user.role),
                    action: "auth.login_blocked_lockout",
                    target_type: "user",
                    target_id: Some(&user.id.to_string()),
                    result: "denied",
                    ip_address: Some(&ip),
                    metadata: json!({"retry_after_secs": secs}),
                },
            )
            .await;
            return Err(ApiError::TooManyRequests {
                message: "Akun dikunci sementara karena terlalu banyak percobaan gagal. Silakan coba lagi nanti.".to_string(),
                retry_after_secs: secs,
            });
        }
    }

    let ok = verify_password(payload.password, user.password_hash.clone()).await?;
    if !ok || !user.is_active {
        let mut new_attempts = user.failed_login_attempts + 1;
        let mut locked_until: Option<DateTime<Utc>> = None;
        if !ok && new_attempts >= settings.lockout_max_attempts {
            locked_until = Some(now + Duration::minutes(settings.lockout_duration_minutes));
            new_attempts = 0;
        }
        if !ok {
            let _ = sqlx::query(
                "UPDATE users SET failed_login_attempts = $1, locked_until = $2, updated_at = NOW() WHERE id = $3",
            )
            .bind(new_attempts)
            .bind(locked_until)
            .bind(user.id)
            .execute(&state.pool)
            .await;
        }
        let reason = if !user.is_active {
            "inactive_account"
        } else if locked_until.is_some() {
            "invalid_password_locked"
        } else {
            "invalid_password"
        };
        let _ = log_audit(
            &state.pool,
            AuditEntry {
                actor_id: Some(user.id),
                actor_username: Some(&user.username),
                actor_role: Some(&user.role),
                action: "auth.login_failed",
                target_type: "user",
                target_id: Some(&user.id.to_string()),
                result: "failure",
                ip_address: Some(&ip),
                metadata: json!({"reason": reason}),
            },
        )
        .await;
        if !user.is_active {
            return Err(ApiError::forbidden(
                "ACCOUNT_INACTIVE",
                "Akun Anda tidak aktif. Hubungi superadmin sekolah.",
            ));
        }
        if locked_until.is_some() {
            return Err(ApiError::TooManyRequests {
                message: format!(
                    "Akun dikunci sementara selama {} menit setelah {} percobaan gagal.",
                    settings.lockout_duration_minutes, settings.lockout_max_attempts
                ),
                retry_after_secs: (settings.lockout_duration_minutes * 60) as u64,
            });
        }
        return Err(ApiError::unauthorized("Username atau password salah."));
    }

    let role =
        Role::from_str(&user.role).map_err(|_| ApiError::unauthorized("Role akun tidak valid."))?;

    let raw_session = generate_token();
    let token_hash = hash_token(&raw_session);
    let csrf_token = generate_token();
    let ttl_secs = state.config.session_ttl_hours * 3600;
    let expires_at = now + Duration::seconds(ttl_secs);
    let ua: Option<String> = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(255).collect());

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "UPDATE users SET failed_login_attempts = 0, locked_until = NULL, last_login_at = $1, updated_at = $1 WHERE id = $2",
    )
    .bind(now)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO sessions (token_hash, csrf_token, user_id, ip_address, user_agent, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(&token_hash)
    .bind(&csrf_token)
    .bind(user.id)
    .bind(&ip)
    .bind(ua.as_deref())
    .bind(expires_at)
    .execute(&mut *tx)
    .await?;

    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(&user.role),
            action: "auth.login",
            target_type: "user",
            target_id: Some(&user.id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"must_change_password": user.must_change_password}),
        },
    )
    .await?;
    tx.commit().await?;

    state.login_limiter.clear(&format!("ip:{ip}"));

    let jar = jar
        .add(build_session_cookie(
            raw_session,
            state.config.cookie_secure,
            ttl_secs,
        ))
        .add(build_csrf_cookie(
            csrf_token.clone(),
            state.config.cookie_secure,
            ttl_secs,
        ));

    Ok((
        jar,
        Json(AuthResponse {
            user: UserSummary {
                id: user.id,
                username: user.username,
                name: user.name,
                role,
                is_active: user.is_active,
                must_change_password: user.must_change_password,
            },
            csrf_token,
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    responses((status = 200, description = "Logout berhasil", body = MessageResponse)),
    tag = "Auth"
)]
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    user: AuthUser,
) -> ApiResult<(CookieJar, Json<MessageResponse>)> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    sqlx::query("DELETE FROM sessions WHERE id = $1")
        .bind(user.session_id)
        .execute(&state.pool)
        .await?;

    let _ = log_audit(
        &state.pool,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "auth.logout",
            target_type: "user",
            target_id: Some(&user.id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({}),
        },
    )
    .await;

    let jar = jar
        .add(clear_cookie(
            SESSION_COOKIE,
            state.config.cookie_secure,
            true,
        ))
        .add(clear_cookie(CSRF_COOKIE, state.config.cookie_secure, false));

    Ok((
        jar,
        Json(MessageResponse {
            message: "Logout berhasil.".to_string(),
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    responses(
        (status = 200, description = "Profil pengguna aktif", body = AuthResponse),
        (status = 401, description = "Belum login")
    ),
    tag = "Auth"
)]
pub async fn me(user: AuthUser) -> Json<AuthResponse> {
    Json(AuthResponse {
        user: UserSummary {
            id: user.id,
            username: user.username,
            name: user.name,
            role: user.role,
            is_active: user.is_active,
            must_change_password: user.must_change_password,
        },
        csrf_token: user.csrf_token,
    })
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/change-password",
    request_body = ChangePasswordRequest,
    responses(
        (status = 200, description = "Password berhasil diubah", body = MessageResponse),
        (status = 422, description = "Validasi gagal")
    ),
    tag = "Auth"
)]
pub async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Json(payload): Json<ChangePasswordRequest>,
) -> ApiResult<Json<MessageResponse>> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    if let Err(msg) = validate_password(&payload.new_password) {
        return Err(ApiError::unprocessable("INVALID_PASSWORD", msg));
    }
    if payload.new_password != payload.confirm_password {
        return Err(ApiError::unprocessable(
            "PASSWORD_MISMATCH",
            "Konfirmasi password baru tidak cocok.",
        ));
    }
    if payload.current_password == payload.new_password {
        return Err(ApiError::unprocessable(
            "PASSWORD_UNCHANGED",
            "Password baru harus berbeda dari password saat ini.",
        ));
    }

    let current_hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(user.id)
        .fetch_one(&state.pool)
        .await?;

    if !verify_password(payload.current_password, current_hash).await? {
        return Err(ApiError::unprocessable(
            "WRONG_CURRENT_PASSWORD",
            "Password saat ini salah.",
        ));
    }

    let new_hash = hash_password(payload.new_password).await?;
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "UPDATE users SET password_hash = $1, must_change_password = FALSE, updated_at = NOW() WHERE id = $2",
    )
    .bind(&new_hash)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;

    // Revoke other active sessions after password change.
    sqlx::query("DELETE FROM sessions WHERE user_id = $1 AND id <> $2")
        .bind(user.id)
        .bind(user.session_id)
        .execute(&mut *tx)
        .await?;

    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "auth.password_changed",
            target_type: "user",
            target_id: Some(&user.id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"was_forced": user.must_change_password}),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: "Password berhasil diperbarui.".to_string(),
    }))
}
