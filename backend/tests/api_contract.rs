use axum::{
    body::Body,
    http::{header, Request, StatusCode},
};
use http_body_util::BodyExt;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use sch_care_backend::{config::Config, http::build_router, state::AppState};

fn test_state() -> AppState {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy("postgres://test:test@127.0.0.1:5432/test_nonexistent")
        .expect("lazy pool");
    let cfg = Config {
        host: "127.0.0.1".into(),
        port: 8080,
        database_url: "postgres://test:test@127.0.0.1:5432/test_nonexistent".into(),
        db_max_connections: 2,
        db_min_connections: 1,
        storage_dir: std::env::temp_dir().join("sch-care-api-contract-storage"),
        cookie_secure: true,
        allowed_origins: vec!["https://sch-care.example.sch.id".into()],
        trust_proxy: false,
        session_ttl_hours: 12,
        auto_confirm_interval_minutes: 15,
        auto_migrate: false,
        image_max_concurrency: 1,
        tokio_worker_threads: 2,
    };
    AppState::new(pool, cfg)
}

#[tokio::test]
async fn openapi_spec_contains_all_core_paths_and_headers() {
    let app = build_router(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::X_CONTENT_TYPE_OPTIONS).unwrap(),
        "nosniff"
    );
    assert_eq!(res.headers().get(header::X_FRAME_OPTIONS).unwrap(), "DENY");
    assert!(res
        .headers()
        .contains_key(header::STRICT_TRANSPORT_SECURITY));
    assert!(res.headers().contains_key(header::CONTENT_SECURITY_POLICY));

    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let doc: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(doc["info"]["title"], "SCH Care API");

    let paths = doc["paths"].as_object().expect("paths object");
    for required in [
        "/api/v1/auth/login",
        "/api/v1/auth/logout",
        "/api/v1/auth/me",
        "/api/v1/auth/change-password",
        "/api/v1/reports/feed",
        "/api/v1/reports/mine",
        "/api/v1/reports",
        "/api/v1/reports/{id}",
        "/api/v1/reports/{id}/messages",
        "/api/v1/reports/{id}/confirm",
        "/api/v1/reports/{id}/objections",
        "/api/v1/attachments/{id}",
        "/api/v1/admin/reports",
        "/api/v1/admin/reports/{id}/status",
        "/api/v1/admin/reports/{id}/priority",
        "/api/v1/admin/reports/{id}/reject",
        "/api/v1/admin/reports/{id}/resolve",
        "/api/v1/admin/reports/{id}/duplicate",
        "/api/v1/admin/stats",
        "/api/v1/superadmin/overview",
        "/api/v1/superadmin/users",
        "/api/v1/superadmin/categories",
        "/api/v1/superadmin/locations",
        "/api/v1/superadmin/settings",
        "/api/v1/superadmin/faqs",
        "/api/v1/superadmin/audit-logs",
        "/api/v1/superadmin/change-history",
        "/api/v1/superadmin/backups",
    ] {
        assert!(
            paths.contains_key(required),
            "missing OpenAPI path {required}"
        );
    }
    // Verify PRD 4.2/4.3/6.5: no admin/superadmin report DELETE endpoint exists.
    assert!(
        paths["/api/v1/admin/reports"].get("delete").is_none(),
        "admin report DELETE must not exist"
    );
    assert!(
        paths.get("/api/v1/admin/reports/{id}").is_none(),
        "admin report DELETE path must not exist"
    );
}

#[tokio::test]
async fn mutating_request_without_csrf_is_rejected() {
    let app = build_router(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/logout")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["code"], "CSRF_MISSING");
}

#[tokio::test]
async fn mutating_login_from_disallowed_origin_is_rejected() {
    let app = build_router(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header(header::ORIGIN, "https://evil.example")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"alice","password":"password123"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["code"], "CSRF_ORIGIN_DENIED");
}

#[tokio::test]
async fn protected_get_without_session_returns_401() {
    let app = build_router(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["code"], "UNAUTHORIZED");
}
