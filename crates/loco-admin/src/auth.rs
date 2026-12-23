//! Panel login, logout, and the login guard.
//!
//! The panel never owns an identity store: [`AdminAuthenticator`] is
//! implemented by the host application (for example against its users
//! model), and the framework issues the same JWT the host's extractor
//! already validates. Like Filament, an anonymous browser visit to a
//! protected panel is redirected to the login page instead of receiving a
//! bare 401 - except HTMX fragment requests, which get 401 so the client can
//! handle them.

use std::sync::Arc;

use async_trait::async_trait;
use axum::extract::{Extension, FromRequestParts, Query, State};
use axum::http::request::Parts;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use loco_rs::app::AppContext;
use loco_rs::auth::jwt::{UserClaims, JWT};
use loco_rs::controller::extractor::auth::JWT as JwtExtractor;
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::error::{AdminError, AdminResult};
use crate::panel::PanelConfig;
use crate::views;

/// Cookie name used when the host config doesn't name one.
pub const DEFAULT_COOKIE_NAME: &str = "auth_token";

/// Host-side credential check for the panel login form.
#[async_trait]
pub trait AdminAuthenticator: Send + Sync {
    /// Verify `email`/`password`; return the principal pid on success.
    async fn authenticate(
        &self,
        db: &DatabaseConnection,
        email: &str,
        password: &str,
    ) -> AdminResult<Option<String>>;
}

/// Panel-level access policy: who may enter the panel at all.
///
/// Enforced on every panel route (dashboard, resources, pages, uploads,
/// relations, export) after authentication and before any handler runs.
/// **Deny by default**: a panel without a policy denies every principal, so
/// hosts must supply one - a valid host JWT alone is never enough.
/// Resource and page policies still apply on top.
#[async_trait]
pub trait PanelAccess: Send + Sync {
    /// Whether `principal` may use the panel (may query the database, so
    /// role lookups are allowed).
    async fn can_access(&self, db: &DatabaseConnection, principal: &UserClaims) -> bool;
}

/// Explicit opt-in to the pre-0.2 behaviour: every authenticated principal
/// may use the panel. Prefer an application policy in production.
pub struct AllowAllPanelAccess;

#[async_trait]
impl PanelAccess for AllowAllPanelAccess {
    async fn can_access(&self, _db: &DatabaseConnection, _principal: &UserClaims) -> bool {
        true
    }
}

/// Request extension carrying the login path for the auth extractor.
#[derive(Clone, Debug)]
pub struct LoginPath(pub String);

/// Authenticated panel principal, extracted from the host's JWT.
///
/// For valid tokens it behaves like [`loco_rs::controller::extractor::auth::JWT`].
/// Anonymous browser requests are redirected to the login page instead of
/// receiving a bare 401; anonymous HTMX requests answer 401 so the client can
/// handle them. The redirect target comes from the [`LoginPath`] extension
/// installed by the panel when login is enabled.
pub struct PanelAuth {
    /// Claims of the authenticated principal.
    pub claims: UserClaims,
}

impl FromRequestParts<AppContext> for PanelAuth {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppContext,
    ) -> Result<Self, Self::Rejection> {
        let jwt = match JwtExtractor::from_request_parts(parts, state).await {
            Ok(jwt) => jwt,
            Err(_) => return Err(anonymous_rejection(parts)),
        };
        if let Some(limiter) = parts
            .extensions
            .get::<std::sync::Arc<crate::rate_limit::RateLimiter>>()
        {
            if let Err(retry_after) = limiter.check(&jwt.claims.pid) {
                return Err(crate::rate_limit::rate_limited_response(retry_after));
            }
        }
        // Deny by default: no policy installed means no access.
        let Some(access) = parts
            .extensions
            .get::<std::sync::Arc<dyn PanelAccess>>()
            .cloned()
        else {
            return Err(AdminError::Forbidden.into_response());
        };
        if access.can_access(&state.db, &jwt.claims).await {
            Ok(Self { claims: jwt.claims })
        } else {
            Err(AdminError::Forbidden.into_response())
        }
    }
}

/// Redirect anonymous browsers to the login page; HTMX requests get 401.
fn anonymous_rejection(parts: &Parts) -> Response {
    if parts.headers.contains_key("hx-request") {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    let Some(login) = parts.extensions.get::<LoginPath>() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    let next_url = parts
        .uri
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");
    let target = if next_url.starts_with('/')
        && !next_url.starts_with("//")
        && !next_url.contains(['&', ' ', '%', '#'])
    {
        format!("{}?next={next_url}", login.0)
    } else {
        login.0.clone()
    };
    Redirect::to(&target).into_response()
}

/// Name of the auth cookie from Loco config (falls back to
/// [`DEFAULT_COOKIE_NAME`]).
#[must_use]
pub fn cookie_name(config: &loco_rs::config::Config) -> String {
    use loco_rs::config::{JWTLocation, JWTLocationConfig};

    let location = config
        .auth
        .as_ref()
        .and_then(|auth| auth.jwt.as_ref())
        .and_then(|jwt| jwt.location.as_ref());
    match location {
        Some(JWTLocationConfig::Single(JWTLocation::Cookie { name })) => name.clone(),
        Some(JWTLocationConfig::Multiple(locations)) => locations
            .iter()
            .find_map(|location| match location {
                JWTLocation::Cookie { name } => Some(name.clone()),
                _ => None,
            })
            .unwrap_or_else(|| DEFAULT_COOKIE_NAME.to_string()),
        _ => DEFAULT_COOKIE_NAME.to_string(),
    }
}

#[derive(Clone)]
struct LoginState {
    panel: Arc<PanelConfig>,
    authenticator: Arc<dyn AdminAuthenticator>,
}

/// Query parameters of the login page.
#[derive(Debug, Deserialize)]
pub struct LoginNext {
    /// Where to go after a successful login (must be a relative path).
    pub next: Option<String>,
}

/// Submitted credentials.
#[derive(Debug, Deserialize)]
pub struct LoginForm {
    /// Account email.
    pub email: String,
    /// Account password.
    pub password: String,
    /// "Remember me" checkbox value, when checked.
    #[serde(default)]
    pub remember: Option<String>,
}

/// Accept only same-origin relative paths for post-login navigation.
fn safe_next(next: Option<&str>) -> Option<&str> {
    next.filter(|next| {
        next.starts_with('/') && !next.starts_with("//") && !next.contains(['&', ' ', '%', '#'])
    })
}

/// Register the panel's login routes (`{panel}/login`).
pub fn login_routes(panel: Arc<PanelConfig>, authenticator: Arc<dyn AdminAuthenticator>) -> Routes {
    let state = LoginState {
        panel,
        authenticator,
    };
    Routes::new()
        .prefix(&format!("{}/login", state.panel.path))
        .add("", get(login_form).post(login_submit))
        .layer(axum::middleware::from_fn(crate::csrf::same_origin_guard))
        .layer(Extension(state))
}

fn render_login(
    v: &TeraView,
    state: &LoginState,
    error: Option<&str>,
    email: Option<&str>,
    remember: bool,
    next: Option<&str>,
) -> AdminResult<Response> {
    views::render_template(
        v,
        views::LOGIN_TEMPLATE,
        serde_json::json!({
            "panel": { "name": state.panel.name, "path": state.panel.path },
            "theme": state.panel.theme,
            "error": error,
            "email": email,
            "remember": remember,
            "next": next,
        }),
    )
}

/// GET the login form.
async fn login_form(
    ViewEngine(v): ViewEngine<TeraView>,
    Extension(state): Extension<LoginState>,
    Query(next): Query<LoginNext>,
) -> AdminResult<Response> {
    render_login(
        &v,
        &state,
        None,
        None,
        false,
        safe_next(next.next.as_deref()),
    )
}

/// POST credentials: sets the auth cookie and redirects on success.
async fn login_submit(
    State(ctx): State<AppContext>,
    ViewEngine(v): ViewEngine<TeraView>,
    Extension(state): Extension<LoginState>,
    Query(next): Query<LoginNext>,
    Form(params): Form<LoginForm>,
) -> AdminResult<Response> {
    let pid = state
        .authenticator
        .authenticate(&ctx.db, &params.email, &params.password)
        .await?;

    let remember = params
        .remember
        .as_deref()
        .is_some_and(|value| !matches!(value, "" | "0" | "false" | "off"));
    let next = safe_next(next.next.as_deref());

    let Some(pid) = pid else {
        let mut response = render_login(
            &v,
            &state,
            Some("Invalid email or password."),
            Some(&params.email),
            remember,
            next,
        )?;
        *response.status_mut() = StatusCode::UNAUTHORIZED;
        return Ok(response);
    };

    let jwt_config = ctx
        .config
        .get_jwt_config()
        .map_err(|err| AdminError::internal(err.to_string()))?;
    let token = JWT::new(&jwt_config.secret)
        .generate_token(jwt_config.expiration, pid, serde_json::Map::new())
        .map_err(|err| AdminError::internal(err.to_string()))?;

    let cookie = auth_cookie(
        &cookie_name(&ctx.config),
        &token,
        state.panel.cookie_secure,
        remember.then_some(jwt_config.expiration),
    );

    let target = next
        .map(ToString::to_string)
        .unwrap_or_else(|| state.panel.path.clone());

    let mut response = Redirect::to(&target).into_response();
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }
    Ok(response)
}

/// POST logout: clears the auth cookie and returns to the login page.
pub async fn logout(
    State(ctx): State<AppContext>,
    Extension(panel): Extension<Arc<PanelConfig>>,
) -> Response {
    let cookie = cleared_auth_cookie(&cookie_name(&ctx.config), panel.cookie_secure);
    let mut response = Redirect::to(&format!("{}/login", panel.path)).into_response();
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }
    response
}

/// `Set-Cookie` value for a successful panel login.
///
/// `Secure` is on unless the panel opted out for local HTTP development
/// (`PanelConfig::without_secure_cookies`).
fn auth_cookie(name: &str, token: &str, secure: bool, remember_seconds: Option<u64>) -> String {
    let mut cookie = format!("{name}={token}; Path=/; HttpOnly; SameSite=Lax");
    if secure {
        cookie.push_str("; Secure");
    }
    if let Some(seconds) = remember_seconds {
        cookie.push_str(&format!("; Max-Age={seconds}"));
    }
    cookie
}

/// `Set-Cookie` value that clears the panel auth cookie.
fn cleared_auth_cookie(name: &str, secure: bool) -> String {
    let mut cookie = format!("{name}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax");
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

#[cfg(test)]
mod tests {
    use super::{auth_cookie, cleared_auth_cookie};

    #[test]
    fn auth_cookie_is_secure_by_default() {
        let cookie = auth_cookie("auth_token", "tok", true, None);
        assert_eq!(
            cookie,
            "auth_token=tok; Path=/; HttpOnly; SameSite=Lax; Secure"
        );
    }

    #[test]
    fn auth_cookie_can_drop_secure_for_local_http() {
        let cookie = auth_cookie("auth_token", "tok", false, None);
        assert!(!cookie.contains("Secure"), "got: {cookie}");
    }

    #[test]
    fn auth_cookie_adds_max_age_for_remembered_logins() {
        let cookie = auth_cookie("auth_token", "tok", true, Some(3600));
        assert!(cookie.contains("Max-Age=3600"), "got: {cookie}");
        assert!(cookie.contains("Secure"), "got: {cookie}");
    }

    #[test]
    fn cleared_cookie_expires_and_keeps_secure() {
        let cookie = cleared_auth_cookie("auth_token", true);
        assert!(cookie.contains("Max-Age=0"), "got: {cookie}");
        assert!(cookie.contains("Secure"), "got: {cookie}");
        assert!(cookie.starts_with("auth_token=;"), "got: {cookie}");
        let insecure = cleared_auth_cookie("auth_token", false);
        assert!(!insecure.contains("Secure"), "got: {insecure}");
    }
}
