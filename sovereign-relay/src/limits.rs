use std::collections::HashMap;
use std::time::{Duration, Instant};

/// # Security
/// Enforces rate limiting to prevent blob flooding (DoS).
/// Blobs older than 7 days are automatically purged.
pub struct Limits {
    pub max_blob_size: usize,
    pub rate_limit_per_second: u32,
    pub retention_days: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_blob_size: 65536, // 64KB
            rate_limit_per_second: 10,
            retention_days: 7,
        }
    }
}

/// Per-token sliding-window rate limiter.
///
/// # Security
/// Prevents a single anonymous token from flooding the relay with blobs.
/// The window resets every second; no IP addresses are tracked.
pub struct RateLimiter {
    /// Maps recipient token → (request_count, window_start)
    windows: HashMap<String, (u32, Instant)>,
    max_per_second: u32,
}

impl RateLimiter {
    pub fn new(max_per_second: u32) -> Self {
        Self {
            windows: HashMap::new(),
            max_per_second,
        }
    }

    /// Returns `true` if the request should be allowed, `false` if rate-limited.
    pub fn check_rate_limit(&mut self, token: &str) -> bool {
        let now = Instant::now();
        let entry = self.windows.entry(token.to_string()).or_insert((0, now));

        // Reset the window if more than 1 second has passed.
        if now.duration_since(entry.1) >= Duration::from_secs(1) {
            *entry = (0, now);
        }

        if entry.0 >= self.max_per_second {
            return false; // Rate-limited.
        }

        entry.0 += 1;
        true
    }
}

