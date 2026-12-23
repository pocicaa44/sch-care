pub mod admin;
pub mod auth;
pub mod common;
pub mod reports;
pub mod superadmin;

use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderValue, Method},
    middleware,
    routing::{delete, get, patch, post, put},
    Json, Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa::OpenApi;

use crate::{
    openapi::ApiDoc,
    security::{csrf::csrf_middleware, headers::security_headers_middleware},
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    let api_v1 = Router::new()
        // System & public branding
        .route("/health", get(common::health))
        .route("/branding", get(common::branding))
        // Auth (single portal, no public registration)
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        .route("/auth/change-password", post(auth::change_password))
        // Shared authenticated resources
        .route("/catalog", get(common::catalog))
        .route("/notifications", get(common::list_notifications))
        .route(
            "/notifications/read-all",
            post(common::mark_all_notifications_read),
        )
        .route(
            "/notifications/{id}/read",
            post(common::mark_notification_read),
        )
        .route("/faqs", get(common::list_faqs))
        // Reports (public feed, own list, CRUD, messages, objections, confirm, attachments)
        .route("/reports/feed", get(reports::public_feed))
        .route("/reports/mine", get(reports::my_reports))
        .route("/reports", post(reports::create_report))
        .route("/reports/{id}", get(reports::get_report))
        .route("/reports/{id}", put(reports::update_report))
        .route("/reports/{id}", delete(reports::soft_delete_report))
        .route("/reports/{id}/messages", post(reports::send_message))
        .route("/reports/{id}/confirm", post(reports::confirm_resolution))
        .route("/reports/{id}/objections", post(reports::create_objection))
        .route("/attachments/{id}", get(reports::get_attachment))
        // Admin operational endpoints (note: no report DELETE endpoint per PRD 4.2/4.3/6.5)
        .route("/admin/reports", get(admin::list_admin_reports))
        .route("/admin/reports/{id}/status", post(admin::update_status))
        .route("/admin/reports/{id}/priority", post(admin::update_priority))
        .route("/admin/reports/{id}/reject", post(admin::reject_report))
        .route("/admin/reports/{id}/resolve", post(admin::resolve_report))
        .route("/admin/reports/{id}/duplicate", post(admin::mark_duplicate))
        .route("/admin/stats", get(admin::admin_stats))
        // Superadmin system management endpoints
        .route("/superadmin/overview", get(superadmin::overview))
        .route(
            "/superadmin/users",
            get(superadmin::list_users).post(superadmin::create_user),
        )
        .route("/superadmin/users/{id}", patch(superadmin::update_user))
        .route(
            "/superadmin/users/{id}/reset-password",
            post(superadmin::reset_password),
        )
        .route(
            "/superadmin/users/{id}/toggle-active",
            post(superadmin::toggle_user_active),
        )
        .route(
            "/superadmin/categories",
            get(superadmin::list_categories).post(superadmin::create_category),
        )
        .route(
            "/superadmin/categories/{id}",
            patch(superadmin::update_category).delete(superadmin::delete_category),
        )
        .route(
            "/superadmin/locations",
            get(superadmin::list_locations).post(superadmin::create_location),
        )
        .route(
            "/superadmin/locations/{id}",
            patch(superadmin::update_location).delete(superadmin::delete_location),
        )
        .route(
            "/superadmin/settings",
            get(superadmin::get_settings).put(superadmin::update_settings),
        )
        .route(
            "/superadmin/faqs",
            get(superadmin::list_all_faqs).post(superadmin::create_faq),
        )
        .route(
            "/superadmin/faqs/{id}",
            patch(superadmin::update_faq).delete(superadmin::delete_faq),
        )
        .route("/superadmin/audit-logs", get(superadmin::list_audit_logs))
        .route(
            "/superadmin/change-history",
            get(superadmin::list_change_history),
        )
        .route("/superadmin/backups", get(superadmin::list_backups))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            csrf_middleware,
        ));

    let mut router = Router::new()
        .route(
            "/api/openapi.json",
            get(|| async { Json(ApiDoc::openapi()) }),
        )
        .nest("/api/v1", api_v1)
        .layer(DefaultBodyLimit::max(32 * 1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_headers_middleware,
        ));

    if !state.config.allowed_origins.is_empty() {
        let origins: Vec<HeaderValue> = state
            .config
            .allowed_origins
            .iter()
            .filter_map(|o| HeaderValue::from_str(o).ok())
            .collect();
        if !origins.is_empty() {
            router = router.layer(
                CorsLayer::new()
                    .allow_origin(origins)
                    .allow_credentials(true)
                    .allow_methods([
                        Method::GET,
                        Method::POST,
                        Method::PUT,
                        Method::PATCH,
                        Method::DELETE,
                    ])
                    .allow_headers([
                        header::CONTENT_TYPE,
                        header::AUTHORIZATION,
                        header::HeaderName::from_static("x-csrf-token"),
                    ]),
            );
        }
    }

    router.with_state(state)
}
