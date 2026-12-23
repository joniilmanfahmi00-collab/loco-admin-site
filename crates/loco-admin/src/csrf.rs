//! Same-origin guard for state-changing panel requests.
//!
//! Panel forms are ordinary browser requests authenticated by a cookie, so a
//! cross-site page could otherwise submit them on the visitor's behalf. Every
//! unsafe method (`POST`, `PUT`, `PATCH`, `DELETE`, ...) must therefore come
//! from the panel's own origin.
//!
//! This reuses Loco's [`is_cross_site`] check instead of inventing a second
//! notion of origin: `Sec-Fetch-Site` decides when the browser sends it
//! (`same-origin` and `none` pass, `same-site` does not), otherwise `Origin`
//! must match `Host`, and requests with neither header (curl, tests,
//! server-to-server) pass because no browser page is involved. A strict
//! origin check is the minimum the issue asks for; a token scheme would need
//! a hidden field in every form and is left as a future strengthening.

use axum::extract::Request;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use loco_rs::controller::middleware::forgery_protection::{is_cross_site, is_unsafe};

/// Whether `method` + `headers` look like a cross-site forgery attempt.
fn is_forged(method: &Method, headers: &HeaderMap) -> bool {
    is_unsafe(method) && is_cross_site(headers, &[])
}

/// Middleware answering `403 cross_site_request` to cross-site state-changing
/// requests (see the module docs for the exact rules).
pub async fn same_origin_guard(request: Request, next: Next) -> Response {
    if is_forged(request.method(), request.headers()) {
        return (StatusCode::FORBIDDEN, "cross_site_request").into_response();
    }
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::is_forged;
    use axum::http::{HeaderMap, HeaderValue, Method};

    fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(
                axum::http::HeaderName::from_bytes(name.as_bytes()).expect("valid header name"),
                HeaderValue::from_str(value).expect("valid header"),
            );
        }
        map
    }

    #[test]
    fn safe_methods_are_never_checked() {
        let evil = headers(&[("origin", "https://evil.example")]);
        assert!(!is_forged(&Method::GET, &evil));
        assert!(!is_forged(&Method::HEAD, &evil));
        assert!(!is_forged(&Method::OPTIONS, &evil));
    }

    #[test]
    fn cross_site_origin_is_refused() {
        let cross = headers(&[
            ("origin", "https://evil.example"),
            ("host", "panel.example"),
        ]);
        assert!(is_forged(&Method::POST, &cross));
        assert!(is_forged(&Method::DELETE, &cross));
    }

    #[test]
    fn same_origin_origin_passes() {
        let same = headers(&[
            ("origin", "https://panel.example"),
            ("host", "panel.example"),
        ]);
        assert!(!is_forged(&Method::POST, &same));

        // A non-default port must match too.
        let same_port = headers(&[
            ("origin", "http://127.0.0.1:3000"),
            ("host", "127.0.0.1:3000"),
        ]);
        assert!(!is_forged(&Method::POST, &same_port));
        let wrong_port = headers(&[
            ("origin", "http://127.0.0.1:3001"),
            ("host", "127.0.0.1:3000"),
        ]);
        assert!(is_forged(&Method::POST, &wrong_port));
    }

    #[test]
    fn sec_fetch_site_decides_when_sent() {
        let site = |value: &str| headers(&[("sec-fetch-site", value)]);
        assert!(!is_forged(&Method::POST, &site("same-origin")));
        assert!(!is_forged(&Method::POST, &site("none")));
        assert!(is_forged(&Method::POST, &site("same-site")));
        assert!(is_forged(&Method::POST, &site("cross-site")));
    }

    #[test]
    fn null_origin_is_refused() {
        let null = headers(&[("origin", "null"), ("host", "panel.example")]);
        assert!(is_forged(&Method::POST, &null));
    }

    #[test]
    fn requests_without_browser_headers_pass() {
        assert!(!is_forged(&Method::POST, &HeaderMap::new()));
    }
}
