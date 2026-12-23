use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use sch_care_backend::{
    config::Config,
    db::{connect_pool, run_migrations},
    domain::validation::{normalize_username, validate_password, validate_text, NAME_MAX},
    http::build_router,
    jobs::scheduler::spawn_scheduler,
    repo::audit::{log_audit, AuditEntry},
    security::password::hash_password,
    state::AppState,
};

fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let cfg = Config::from_env().map_err(anyhow::Error::msg)?;

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(cfg.tokio_worker_threads)
        .enable_all()
        .build()?;

    rt.block_on(async_main(cfg))
}

async fn async_main(cfg: Config) -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("serve");

    let pool = connect_pool(&cfg).await?;

    match cmd {
        "migrate" => {
            run_migrations(&pool).await?;
            tracing::info!("database migrations applied");
            Ok(())
        }
        "create-superadmin" => {
            // Secure provisioning CLI per PRD 5.3; password is read from env or stdin, never CLI args.
            let username_raw = arg_value(&args, "--username")
                .ok_or_else(|| anyhow::anyhow!("Gunakan: create-superadmin --username <user> --name <nama> (password via env SCH_CARE_BOOTSTRAP_PASSWORD)"))?;
            let name_raw = arg_value(&args, "--name").unwrap_or("Superadmin SCH Care");
            let password = std::env::var("SCH_CARE_BOOTSTRAP_PASSWORD")
                .map_err(|_| anyhow::anyhow!("Atur env SCH_CARE_BOOTSTRAP_PASSWORD sebelum menjalankan create-superadmin."))?;

            let username = normalize_username(username_raw).map_err(anyhow::Error::msg)?;
            let name = validate_text("Nama", name_raw, 2, NAME_MAX).map_err(anyhow::Error::msg)?;
            validate_password(&password).map_err(anyhow::Error::msg)?;

            if cfg.auto_migrate {
                run_migrations(&pool).await?;
            }
            let hash = hash_password(password).await.map_err(|e| anyhow::anyhow!(e))?;
            let user_id: uuid::Uuid = sqlx::query_scalar(
                r#"
                INSERT INTO users (username, name, password_hash, role, is_active, must_change_password)
                VALUES ($1, $2, $3, 'superadmin', TRUE, FALSE)
                RETURNING id
                "#,
            )
            .bind(&username)
            .bind(&name)
            .bind(&hash)
            .fetch_one(&pool)
            .await?;

            log_audit(
                &pool,
                AuditEntry {
                    actor_id: Some(user_id),
                    actor_username: Some(&username),
                    actor_role: Some("superadmin"),
                    action: "user.superadmin_provisioned",
                    target_type: "user",
                    target_id: Some(&user_id.to_string()),
                    result: "success",
                    ip_address: Some("cli"),
                    metadata: serde_json::json!({"username": username}),
                },
            )
            .await?;

            tracing::info!(%username, "superadmin account provisioned");
            Ok(())
        }
        "record-backup" => {
            let btype = arg_value(&args, "--type").unwrap_or("full");
            let result = arg_value(&args, "--result").unwrap_or("failed");
            let integrity = arg_value(&args, "--integrity").unwrap_or("failed");
            let storage_ref = arg_value(&args, "--ref");
            let size_bytes: Option<i64> = arg_value(&args, "--size").and_then(|s| s.parse().ok());
            let checksum = arg_value(&args, "--sha256");
            let notes = arg_value(&args, "--notes");

            sqlx::query(
                r#"
                INSERT INTO backup_records
                    (backup_type, started_at, finished_at, result, integrity_status, storage_ref, size_bytes, checksum_sha256, notes)
                VALUES ($1, NOW(), NOW(), $2, $3, $4, $5, $6, $7)
                "#,
            )
            .bind(btype)
            .bind(result)
            .bind(integrity)
            .bind(storage_ref)
            .bind(size_bytes)
            .bind(checksum)
            .bind(notes)
            .execute(&pool)
            .await?;

            let _ = log_audit(
                &pool,
                AuditEntry {
                    actor_id: None,
                    actor_username: Some("system"),
                    actor_role: Some("system"),
                    action: if result == "success" { "backup.succeeded" } else { "backup.failed" },
                    target_type: "backup",
                    target_id: storage_ref,
                    result,
                    ip_address: Some("cli"),
                    metadata: serde_json::json!({"type": btype, "integrity": integrity, "size_bytes": size_bytes}),
                },
            )
            .await;

            tracing::info!(result, integrity, "backup record saved");
            Ok(())
        }
        "dump-openapi" => {
            use utoipa::OpenApi;
            let spec = serde_json::to_string_pretty(&sch_care_backend::openapi::ApiDoc::openapi())?;
            println!("{spec}");
            Ok(())
        }
        "serve" => {
            if cfg.auto_migrate {
                run_migrations(&pool).await?;
            }
            tokio::fs::create_dir_all(&cfg.storage_dir).await?;
            let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port).parse()?;
            let state = AppState::new(pool, cfg);
            let (tx, rx) = tokio::sync::watch::channel(false);
            spawn_scheduler(state.clone(), rx);
            let app = build_router(state);

            tracing::info!(%addr, "SCH Care backend listening");
            let listener = tokio::net::TcpListener::bind(addr).await?;
            axum::serve(listener, app)
                .with_graceful_shutdown(shutdown_signal(tx))
                .await?;
            tracing::info!("SCH Care backend stopped cleanly");
            Ok(())
        }
        other => Err(anyhow::anyhow!("Perintah tidak dikenal: {other}. Gunakan serve | migrate | create-superadmin | record-backup | dump-openapi.")),
    }
}

fn arg_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|idx| args.get(idx + 1))
        .map(String::as_str)
}

async fn shutdown_signal(tx: tokio::sync::watch::Sender<bool>) {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        let _ = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    let _ = tx.send(true);
}
