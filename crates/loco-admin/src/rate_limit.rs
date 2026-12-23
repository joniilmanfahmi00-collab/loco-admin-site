//! Per-principal request rate limiting.
//!
//! A fixed-window limiter bounds how many requests one authenticated
//! principal may send to a panel in a window (`docs/14-roadmap.md` Phase 4,
//! `docs/11-security.md` §11.3). State is in-memory and bounded: expired
//! windows are evicted, and when full the oldest windows are evicted instead
//! of clearing all active budgets.
//!
//! The limit is keyed on the authenticated principal (`claims.pid`) inside
//! [`crate::auth::PanelAuth`]; brute-force protection of the login endpoint
//! itself stays a host/reverse-proxy concern (there is no trusted client
//! address in the panel's request context).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::http::header::{HeaderValue, RETRY_AFTER};
use axum::response::{IntoResponse, Response};

use crate::error::AdminError;

/// Default budget: 120 requests per minute per principal.
pub const DEFAULT_RATE_LIMIT: RateLimit = RateLimit {
    max_requests: 120,
    window: Duration::from_secs(60),
};

/// Hard cap on tracked principals (memory bound).
const MAX_TRACKED_PRINCIPALS: usize = 10_000;

/// Per-principal request budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimit {
    /// Maximum requests per window.
    pub max_requests: u32,
    /// Window length.
    pub window: Duration,
}

impl RateLimit {
    /// A budget of `max_requests` requests per `window`.
    #[must_use]
    pub const fn new(max_requests: u32, window: Duration) -> Self {
        Self {
            max_requests,
            window,
        }
    }

    /// A budget of `max_requests` requests per minute.
    #[must_use]
    pub const fn per_minute(max_requests: u32) -> Self {
        Self::new(max_requests, Duration::from_secs(60))
    }
}

impl Default for RateLimit {
    fn default() -> Self {
        DEFAULT_RATE_LIMIT
    }
}

/// One fixed window of a principal.
#[derive(Debug, Clone, Copy)]
struct Window {
    start: Instant,
    count: u32,
}

/// Shared fixed-window limiter state.
#[derive(Debug)]
pub struct RateLimiter {
    limit: RateLimit,
    max_entries: usize,
    entries: Mutex<HashMap<String, Window>>,
}

impl RateLimiter {
    /// A limiter enforcing `limit`.
    #[must_use]
    pub fn new(limit: RateLimit) -> Self {
        Self::with_capacity(limit, MAX_TRACKED_PRINCIPALS)
    }

    /// A limiter enforcing `limit` with an explicit cap on tracked principals.
    #[must_use]
    fn with_capacity(limit: RateLimit, max_entries: usize) -> Self {
        Self {
            limit,
            max_entries: max_entries.max(1),
            entries: Mutex::new(HashMap::new()),
        }
    }

    /// The enforced budget.
    #[must_use]
    pub fn limit(&self) -> RateLimit {
        self.limit
    }

    /// Record one request for `key`; when over budget, returns how long the
    /// principal should wait before retrying.
    ///
    /// # Panics
    ///
    /// Never panics on a poisoned lock: the state is plain counters and is
    /// recovered instead.
    pub fn check(&self, key: &str) -> Result<(), Duration> {
        let now = Instant::now();
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        // Bounded memory: drop expired windows before inserting a new key,
        // and if still at capacity evict the oldest window(s) rather than
        // wiping every active budget.
        if !entries.contains_key(key) && entries.len() >= self.max_entries {
            entries.retain(|_, window| now.duration_since(window.start) < self.limit.window);
            while entries.len() >= self.max_entries {
                let oldest_key = entries
                    .iter()
                    .min_by_key(|(_, window)| window.start)
                    .map(|(k, _)| k.clone());
                if let Some(oldest_key) = oldest_key {
                    entries.remove(&oldest_key);
                } else {
                    break;
                }
            }
        }

        let window = entries.entry(key.to_string()).or_insert(Window {
            start: now,
            count: 0,
        });
        if now.duration_since(window.start) >= self.limit.window {
            *window = Window {
                start: now,
                count: 0,
            };
        }
        if window.count >= self.limit.max_requests {
            return Err(self
                .limit
                .window
                .saturating_sub(now.duration_since(window.start)));
        }
        window.count += 1;
        Ok(())
    }
}

/// Build a `429 Too Many Requests` response carrying a `Retry-After` header.
pub(crate) fn rate_limited_response(retry_after: Duration) -> Response {
    let mut response = AdminError::RateLimited.into_response();
    let seconds = retry_after.as_secs().max(1).to_string();
    if let Ok(value) = HeaderValue::from_str(&seconds) {
        response.headers_mut().insert(RETRY_AFTER, value);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_after_the_budget_and_recovers_with_a_new_window() {
        let limiter = RateLimiter::new(RateLimit::new(2, Duration::from_millis(60)));

        assert!(limiter.check("user-1").is_ok());
        assert!(limiter.check("user-1").is_ok());
        let retry = limiter
            .check("user-1")
            .expect_err("third request is over budget");
        assert!(retry <= Duration::from_millis(60), "got: {retry:?}");

        // Other principals have their own windows.
        assert!(limiter.check("user-2").is_ok());

        std::thread::sleep(Duration::from_millis(80));
        assert!(
            limiter.check("user-1").is_ok(),
            "the window must reset after it expires"
        );
    }

    #[test]
    fn entries_stay_bounded() {
        let limiter = RateLimiter::new(RateLimit::new(1, Duration::from_millis(1)));
        for index in 0..(MAX_TRACKED_PRINCIPALS + 10) {
            let _ = limiter.check(&format!("principal-{index}"));
        }
        let entries = limiter
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len();
        assert!(entries <= MAX_TRACKED_PRINCIPALS, "got: {entries}");
    }

    #[test]
    fn full_map_evicts_oldest_window_without_clearing_other_principals() {
        let limiter = RateLimiter::with_capacity(RateLimit::new(1, Duration::from_secs(60)), 3);

        assert!(limiter.check("oldest").is_ok());
        std::thread::sleep(Duration::from_millis(5));
        assert!(limiter.check("middle").is_ok());
        std::thread::sleep(Duration::from_millis(5));
        assert!(limiter.check("newest").is_ok());

        // Inserting a fourth principal must evict "oldest" while keeping
        // "middle" and "newest" at their exhausted budgets.
        assert!(limiter.check("fourth").is_ok());
        assert!(
            limiter.check("middle").is_err(),
            "middle principal budget must not be wiped on eviction"
        );
        assert!(
            limiter.check("newest").is_err(),
            "newest principal budget must not be wiped on eviction"
        );
        assert!(
            limiter.check("fourth").is_err(),
            "fourth principal budget must be tracked"
        );

        let entries = limiter
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        assert_eq!(entries.len(), 3);
        assert!(!entries.contains_key("oldest"));
    }
}
