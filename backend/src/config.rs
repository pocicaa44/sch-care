use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub db_max_connections: u32,
    pub db_min_connections: u32,
    pub storage_dir: PathBuf,
    pub cookie_secure: bool,
    pub allowed_origins: Vec<String>,
    pub trust_proxy: bool,
    pub session_ttl_hours: i64,
    pub auto_confirm_interval_minutes: u64,
    pub auto_migrate: bool,
    pub image_max_concurrency: usize,
    pub tokio_worker_threads: usize,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL wajib diatur di environment.".to_string())?;
        if database_url.trim().is_empty() {
            return Err("DATABASE_URL tidak boleh kosong.".to_string());
        }

        let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = parse_env("PORT", 8080u16)?;
        let db_max_connections = parse_env("DB_MAX_CONNECTIONS", 8u32)?.clamp(2, 64);
        let db_min_connections =
            parse_env("DB_MIN_CONNECTIONS", 1u32)?.clamp(1, db_max_connections);
        let storage_dir =
            PathBuf::from(std::env::var("STORAGE_DIR").unwrap_or_else(|_| "./storage".to_string()));
        let cookie_secure = parse_bool("COOKIE_SECURE", true);
        let allowed_origins = std::env::var("ALLOWED_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().trim_end_matches('/').to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        let trust_proxy = parse_bool("TRUST_PROXY", true);
        let session_ttl_hours = parse_env("SESSION_TTL_HOURS", 12i64)?.clamp(1, 168);
        let auto_confirm_interval_minutes =
            parse_env("AUTO_CONFIRM_INTERVAL_MINUTES", 15u64)?.clamp(1, 1440);
        let auto_migrate = parse_bool("AUTO_MIGRATE", true);
        let image_max_concurrency = parse_env("IMAGE_MAX_CONCURRENCY", 1usize)?.clamp(1, 4);
        let tokio_worker_threads = parse_env("TOKIO_WORKER_THREADS", 2usize)?.clamp(1, 8);

        Ok(Self {
            host,
            port,
            database_url,
            db_max_connections,
            db_min_connections,
            storage_dir,
            cookie_secure,
            allowed_origins,
            trust_proxy,
            session_ttl_hours,
            auto_confirm_interval_minutes,
            auto_migrate,
            image_max_concurrency,
            tokio_worker_threads,
        })
    }
}

fn parse_env<T: std::str::FromStr>(key: &str, default: T) -> Result<T, String> {
    match std::env::var(key) {
        Ok(val) if !val.trim().is_empty() => val
            .trim()
            .parse::<T>()
            .map_err(|_| format!("Nilai environment {key} tidak valid.")),
        _ => Ok(default),
    }
}

fn parse_bool(key: &str, default: bool) -> bool {
    match std::env::var(key) {
        Ok(val) => match val.trim().to_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => true,
            "0" | "false" | "no" | "off" => false,
            _ => default,
        },
        Err(_) => default,
    }
}
