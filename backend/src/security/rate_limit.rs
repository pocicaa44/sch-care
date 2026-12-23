use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct Bucket {
    count: u32,
    window_start: Instant,
}

/// Bounded in-memory sliding-window limiter for login endpoints (low memory footprint).
pub struct LoginRateLimiter {
    max_entries: usize,
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl LoginRateLimiter {
    pub fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(64),
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// Returns Ok(()) if allowed, or Err(retry_after_secs) if throttled.
    pub fn check_and_record(
        &self,
        key: &str,
        max_attempts: u32,
        window_secs: u64,
    ) -> Result<(), u64> {
        let now = Instant::now();
        let window = Duration::from_secs(window_secs.max(1));
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());

        if map.len() >= self.max_entries {
            map.retain(|_, b| now.duration_since(b.window_start) < window);
            if map.len() >= self.max_entries {
                if let Some(oldest_key) = map
                    .iter()
                    .min_by_key(|(_, b)| b.window_start)
                    .map(|(k, _)| k.clone())
                {
                    map.remove(&oldest_key);
                }
            }
        }

        let entry = map.entry(key.to_string()).or_insert(Bucket {
            count: 0,
            window_start: now,
        });
        if now.duration_since(entry.window_start) >= window {
            entry.count = 0;
            entry.window_start = now;
        }
        if entry.count >= max_attempts {
            let elapsed = now.duration_since(entry.window_start).as_secs();
            return Err(window_secs.saturating_sub(elapsed).max(1));
        }
        entry.count += 1;
        Ok(())
    }

    pub fn clear(&self, key: &str) {
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limiter_blocks_after_limit() {
        let lim = LoginRateLimiter::new(128);
        assert!(lim.check_and_record("ip:1", 2, 60).is_ok());
        assert!(lim.check_and_record("ip:1", 2, 60).is_ok());
        assert!(lim.check_and_record("ip:1", 2, 60).is_err());
        lim.clear("ip:1");
        assert!(lim.check_and_record("ip:1", 2, 60).is_ok());
    }
}
