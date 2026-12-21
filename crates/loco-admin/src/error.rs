//! Structured admin errors mapped to safe HTTP responses.
//!
//! Responses never carry internal details (SQL, paths, secrets):
//! [`AdminError::Internal`] logs the cause server-side and answers with a
//! generic message, following `docs/02-architecture.md` §2.7.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::panel::PanelConfig;

/// Result alias for admin operations.
pub type AdminResult<T> = std::result::Result<T, AdminError>;

/// An error produced while serving an admin request.
#[derive(Debug)]
pub enum AdminError {
    /// The request carries no valid authenticated principal.
    Unauthorized,
    /// The principal is authenticated but not allowed to do this.
    Forbidden,
    /// The panel, page, or record does not exist (or is concealed).
    NotFound,
    /// The operation conflicts with the current state.
    Conflict(String),
    /// Submitted input failed validation.
    Validation(String),
    /// A rate or concurrency limit was hit.
    RateLimited,
    /// An unexpected server-side failure. The cause is logged, never sent.
    Internal(String),
}

impl AdminError {
    /// Create an internal error from any displayable cause.
    pub fn internal(cause: impl Into<String>) -> Self {
        Self::Internal(cause.into())
    }

    /// The HTTP status this error maps to.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// A stable machine-readable error code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unauthorized => "unauthorized",
            Self::Forbidden => "forbidden",
            Self::NotFound => "not_found",
            Self::Conflict(_) => "conflict",
            Self::Validation(_) => "validation_failed",
            Self::RateLimited => "rate_limited",
            Self::Internal(_) => "internal_error",
        }
    }
}

impl std::fmt::Display for AdminError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unauthorized => f.write_str("unauthorized"),
            Self::Forbidden => f.write_str("forbidden"),
            Self::NotFound => f.write_str("not found"),
            Self::Conflict(msg) => write!(f, "conflict: {msg}"),
            Self::Validation(msg) => write!(f, "validation failed: {msg}"),
            Self::RateLimited => f.write_str("rate limited"),
            Self::Internal(cause) => write!(f, "internal error: {cause}"),
        }
    }
}

impl std::error::Error for AdminError {}

/// Panel identity the HTML error page is rendered for.
#[derive(Debug, Clone)]
pub struct ErrorPageContext {
    /// Panel display name.
    pub panel_name: String,
    /// Panel route prefix (the error page's "home" link).
    pub panel_path: String,
    /// Theme tokens exposed to templates as `theme.<key>`.
    pub theme: HashMap<String, String>,
}

impl ErrorPageContext {
    /// Capture the error-page identity of a panel configuration.
    #[must_use]
    pub fn from_config(config: &PanelConfig) -> Arc<Self> {
        Arc::new(Self {
            panel_name: config.name.clone(),
            panel_path: config.path.clone(),
            theme: config.theme.clone(),
        })
    }
}

/// Middleware: turn admin JSON errors into a styled HTML error page for
/// browser requests.
///
/// A request counts as a browser request when it sends
/// `Accept: text/html` and is not an HTMX request. HTMX fragment requests
/// and API-style requests keep the JSON contract untouched, and successful
/// or redirect responses are never rewritten. Only responses whose body is
/// the admin error JSON shape (`error` + `message`) are converted; any
/// other error body passes through unchanged.
pub async fn html_error_pages(
    State(ctx): State<Arc<ErrorPageContext>>,
    req: Request,
    next: Next,
) -> Response {
    let is_browser = !req.headers().contains_key("hx-request")
        && req
            .headers()
            .get(header::ACCEPT)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|accept| accept.contains("text/html"));

    let response = next.run(req).await;
    if !is_browser || !(response.status().is_client_error() || response.status().is_server_error())
    {
        return response;
    }
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|content_type| content_type.contains("application/json"));
    if !is_json {
        return response;
    }

    let status = response.status();
    let (parts, body) = response.into_parts();
    let bytes = match axum::body::to_bytes(body, 64 * 1024).await {
        Ok(bytes) => bytes,
        Err(_) => return Response::from_parts(parts, axum::body::Body::empty()),
    };
    let message = serde_json::from_slice::<serde_json::Value>(&bytes)
        .ok()
        .filter(|value| value.get("error").is_some())
        .and_then(|value| {
            value
                .get("message")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        });
    let Some(message) = message else {
        // Not an admin error body: pass the original response through.
        return Response::from_parts(parts, axum::body::Body::from(bytes));
    };

    let html = crate::views::error_page_html(
        &ctx.panel_name,
        &ctx.panel_path,
        &ctx.theme,
        status.as_u16(),
        &message,
    );
    let mut response = Response::new(axum::body::Body::from(html));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("text/html; charset=utf-8"),
    );
    response
}

impl IntoResponse for AdminError {
    fn into_response(self) -> Response {
        let status = self.status();
        let code = self.code();
        let message = match &self {
            Self::Conflict(msg) | Self::Validation(msg) => msg.clone(),
            Self::Internal(cause) => {
                tracing::error!(error = %cause, "internal admin error");
                "an internal error occurred".to_string()
            }
            Self::Unauthorized => "authentication required".to_string(),
            Self::Forbidden => "access denied".to_string(),
            Self::NotFound => "not found".to_string(),
            Self::RateLimited => "too many requests".to_string(),
        };
        (
            status,
            Json(serde_json::json!({ "error": code, "message": message })),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_mapping_follows_the_architecture_doc() {
        let cases = [
            (
                AdminError::Unauthorized,
                StatusCode::UNAUTHORIZED,
                "unauthorized",
            ),
            (AdminError::Forbidden, StatusCode::FORBIDDEN, "forbidden"),
            (AdminError::NotFound, StatusCode::NOT_FOUND, "not_found"),
            (
                AdminError::Conflict("stale".into()),
                StatusCode::CONFLICT,
                "conflict",
            ),
            (
                AdminError::Validation("bad input".into()),
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
            ),
            (
                AdminError::RateLimited,
                StatusCode::TOO_MANY_REQUESTS,
                "rate_limited",
            ),
            (
                AdminError::Internal("boom".into()),
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
            ),
        ];
        for (err, status, code) in cases {
            assert_eq!(err.status(), status);
            assert_eq!(err.code(), code);
        }
    }
}
