//! Per-principal request rate limiting.
//!
//! A fixed-window limiter bounds how many requests one authenticated
//! principal may send to a panel in a window (`docs/14-roadmap.md` Phase 4,
//! `docs/11-security.md` §11.3). State is in-memory and bounded: expired
//! windows are evicted, and the map never grows past a hard entry cap.
//!
//! The limit protects authenticated panel routes; brute-force protection of
//! the login endpoint itself stays a host/reverse-proxy concern (there is no
//! trusted client address in the panel's request context).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use std::hash::{Hash, Hasher};

use axum::extract::{Request, State};
use axum::http::header::{HeaderValue, AUTHORIZATION, COOKIE, RETRY_AFTER};
use axum::middleware::Next;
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
    entries: Mutex<HashMap<String, Window>>,
}

impl RateLimiter {
    /// A limiter enforcing `limit`.
    #[must_use]
    pub fn new(limit: RateLimit) -> Self {
        Self {
            limit,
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

        // Bounded memory: drop expired windows before adding new ones.
        if entries.len() >= MAX_TRACKED_PRINCIPALS {
            entries.retain(|_, window| now.duration_since(window.start) < self.limit.window);
            if entries.len() >= MAX_TRACKED_PRINCIPALS {
                entries.clear();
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

/// Middleware that enforces the panel's rate limit per client credential.
///
/// The key is a hash of the request's `Authorization` header or, for
/// browser sessions, its `Cookie` header - the credential a principal sends -
/// so no token is retained in memory and no authentication is duplicated here
/// (authorization stays in the handlers). Requests without either header
/// (the login form, public assets) are not limited: brute-force protection of
/// the login endpoint remains a host/reverse-proxy concern.
pub async fn rate_limit(
    State(limiter): State<Arc<RateLimiter>>,
    request: Request,
    next: Next,
) -> Response {
    let credential = request
        .headers()
        .get(AUTHORIZATION)
        .or_else(|| request.headers().get(COOKIE))
        .and_then(|value| value.to_str().ok())
        .map(ToString::to_string);

    if let Some(credential) = credential {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        credential.hash(&mut hasher);
        let key = format!("{:x}", hasher.finish());
        if let Err(retry_after) = limiter.check(&key) {
            let mut response = AdminError::RateLimited.into_response();
            let seconds = retry_after.as_secs().max(1).to_string();
            if let Ok(value) = HeaderValue::from_str(&seconds) {
                response.headers_mut().insert(RETRY_AFTER, value);
            }
            return response;
        }
    }
    next.run(request).await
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
}
