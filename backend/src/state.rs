use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::Semaphore;

use crate::{config::Config, security::rate_limit::LoginRateLimiter};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub login_limiter: Arc<LoginRateLimiter>,
    pub image_semaphore: Arc<Semaphore>,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config) -> Self {
        let img_permits = config.image_max_concurrency;
        Self {
            pool,
            config: Arc::new(config),
            login_limiter: Arc::new(LoginRateLimiter::new(1024)),
            image_semaphore: Arc::new(Semaphore::new(img_permits)),
        }
    }
}
