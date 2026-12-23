//! Panel configuration and mounting into a Loco application.
//!
//! A [`Panel`] owns its configuration, resources, pages, and widgets behind
//! `Arc`s, so mounting can hand cheap clones to every route handler while
//! each request only borrows them through
//! [`PanelContext`](crate::context::PanelContext).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Extension, Path};
use axum::http::{header, StatusCode, Uri};
use axum::response::IntoResponse;
use loco_rs::app::AppContext;
use loco_rs::controller::AppRoutes;
use loco_rs::prelude::*;
use tower_http::timeout::TimeoutLayer;

use crate::audit::{Audit, NoopAudit};
use crate::auth::{AdminAuthenticator, PanelAuth};
use crate::context::PanelContext;
use crate::error::AdminResult;
use crate::navigation::NavItem;
use crate::page::PageOps;
use crate::resource::ResourceOps;
use crate::views;
use crate::widget::{WidgetOps, WidgetRender};

/// Default per-request time budget for admin routes.
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Static configuration of an administration panel.
#[derive(Debug, Clone)]
pub struct PanelConfig {
    /// Panel display name (layout header, page titles).
    pub name: String,
    /// Route prefix, e.g. `/admin`.
    pub path: String,
    /// Navigation entries rendered by the layout.
    pub nav: Vec<NavItem>,
    /// Theme tokens exposed to templates as `theme.<key>`.
    pub theme: HashMap<String, String>,
    /// Time budget applied to every admin route.
    pub request_timeout: Duration,
    /// Per-principal request budget (`None` disables limiting).
    pub rate_limit: Option<crate::rate_limit::RateLimit>,
    /// Limiter shared by every route of this panel (derived from
    /// `rate_limit`; kept here so all route groups share one budget).
    pub rate_limiter: Arc<crate::rate_limit::RateLimiter>,
    /// Mark the auth cookie `Secure` (default `true`). Only disable it for
    /// local HTTP development - see [`PanelConfig::without_secure_cookies`].
    pub cookie_secure: bool,
}

impl PanelConfig {
    /// Create a configuration with the default prefix `/admin`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            path: "/admin".to_string(),
            nav: Vec::new(),
            theme: HashMap::new(),
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
            rate_limit: Some(crate::rate_limit::RateLimit::default()),
            rate_limiter: Arc::new(crate::rate_limit::RateLimiter::new(
                crate::rate_limit::RateLimit::default(),
            )),
            cookie_secure: true,
        }
    }

    /// Set the per-principal request budget.
    #[must_use]
    pub fn rate_limit(mut self, limit: crate::rate_limit::RateLimit) -> Self {
        self.rate_limit = Some(limit);
        self.rate_limiter = Arc::new(crate::rate_limit::RateLimiter::new(limit));
        self
    }

    /// Disable request rate limiting for this panel.
    #[must_use]
    pub fn without_rate_limit(mut self) -> Self {
        self.rate_limit = None;
        self
    }

    /// Drop the `Secure` flag from the auth cookies.
    ///
    /// The flag is on by default; this is only for local development over
    /// plain HTTP, where browsers would otherwise refuse to send the cookie.
    /// Never do this in production.
    #[must_use]
    pub fn without_secure_cookies(mut self) -> Self {
        self.cookie_secure = false;
        self
    }

    /// Override the route prefix.
    #[must_use]
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = path.into();
        self
    }

    /// Append a navigation entry.
    #[must_use]
    pub fn add_nav(mut self, item: NavItem) -> Self {
        self.nav.push(item);
        self
    }

    /// Set a theme token (for example `accent`).
    #[must_use]
    pub fn theme(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.theme.insert(key.into(), value.into());
        self
    }

    /// Override the per-request time budget of admin routes.
    #[must_use]
    pub fn request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = timeout;
        self
    }
}

/// A mountable administration panel.
#[derive(Clone)]
pub struct Panel {
    config: Arc<PanelConfig>,
    resources: Vec<Arc<dyn ResourceOps>>,
    pages: Vec<Arc<dyn PageOps>>,
    widgets: Vec<Arc<dyn WidgetOps>>,
    audit: Arc<dyn Audit>,
    authenticator: Option<Arc<dyn AdminAuthenticator>>,
    access: Option<Arc<dyn crate::auth::PanelAccess>>,
}

impl std::fmt::Debug for Panel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Panel")
            .field("config", &self.config)
            .field("resources", &self.resources.len())
            .field("pages", &self.pages.len())
            .field("widgets", &self.widgets.len())
            .field("access", &self.access.is_some())
            .finish()
    }
}

impl Panel {
    /// Create a panel from its configuration.
    #[must_use]
    pub fn new(config: PanelConfig) -> Self {
        Self {
            config: Arc::new(config),
            resources: Vec::new(),
            pages: Vec::new(),
            widgets: Vec::new(),
            audit: Arc::new(NoopAudit),
            authenticator: None,
            access: None,
        }
    }

    /// Install the panel-level access policy (deny by default without one).
    ///
    /// It is enforced on every panel route after authentication; resource
    /// and page policies still apply on top.
    #[must_use]
    pub fn access(mut self, access: impl crate::auth::PanelAccess + 'static) -> Self {
        self.access = Some(Arc::new(access));
        self
    }

    /// Register a resource on this panel.
    #[must_use]
    pub fn resource(mut self, resource: impl ResourceOps + 'static) -> Self {
        self.resources.push(Arc::new(resource));
        self
    }

    /// Register a custom page on this panel.
    #[must_use]
    pub fn page(mut self, page: impl PageOps + 'static) -> Self {
        self.pages.push(Arc::new(page));
        self
    }

    /// Register a dashboard widget on this panel.
    #[must_use]
    pub fn widget(mut self, widget: impl WidgetOps + 'static) -> Self {
        self.widgets.push(Arc::new(widget));
        self
    }

    /// Install an audit hook for panel mutations.
    #[must_use]
    pub fn audit(mut self, audit: impl Audit + 'static) -> Self {
        self.audit = Arc::new(audit);
        self
    }

    /// Enable the panel login page backed by a host authenticator.
    ///
    /// When set, anonymous browser requests are redirected to
    /// `{panel}/login`, and `{panel}/logout` is registered.
    #[must_use]
    pub fn authenticator(mut self, authenticator: impl AdminAuthenticator + 'static) -> Self {
        self.authenticator = Some(Arc::new(authenticator));
        self
    }

    /// The panel configuration.
    #[must_use]
    pub fn config(&self) -> &PanelConfig {
        &self.config
    }

    /// Registered resources.
    #[must_use]
    pub fn resources(&self) -> &[Arc<dyn ResourceOps>] {
        &self.resources
    }

    /// Registered pages.
    #[must_use]
    pub fn pages(&self) -> &[Arc<dyn PageOps>] {
        &self.pages
    }

    /// Registered widgets.
    #[must_use]
    pub fn widgets(&self) -> &[Arc<dyn WidgetOps>] {
        &self.widgets
    }
}

/// Fail early on invalid registrations (`docs/03-panel-system.md` §3.4).
fn validate(panel: &Panel) {
    let mut seen = HashSet::new();
    for slug in panel
        .resources
        .iter()
        .map(|r| r.slug())
        .chain(panel.pages.iter().map(|p| p.slug()))
    {
        assert!(
            !slug.is_empty(),
            "loco-admin: resource/page slugs must not be empty"
        );
        assert!(
            !matches!(slug, "login" | "logout" | "assets"),
            "loco-admin: `{slug}` is reserved by the panel"
        );
        assert!(
            seen.insert(slug.to_string()),
            "loco-admin: duplicate slug `{slug}` registered in panel `{}`",
            panel.config.name
        );
    }
}

/// Mount the panel's routes (protected by the host app's JWT auth) onto
/// `routes`.
///
/// The bare prefix (`/admin`) is the canonical path; axum 0.8 refuses to
/// register the trailing-slash variant alongside it.
///
/// # Panics
///
/// Panics at startup when two resources/pages share a slug or a slug is
/// empty - registration errors must fail early, not at request time.
pub fn mount(routes: AppRoutes, panel: Panel) -> AppRoutes {
    validate(&panel);

    let config = panel.config.clone();
    let widgets = Arc::new(panel.widgets);
    let login_enabled = panel.authenticator.is_some();
    let access = panel.access.clone();

    let dashboard = {
        let config = config.clone();
        let widgets = widgets.clone();
        move |State(ctx): State<AppContext>,
              ViewEngine(v): ViewEngine<TeraView>,
              auth: PanelAuth,
              uri: Uri| {
            let config = config.clone();
            let widgets = widgets.clone();
            let logout_url = login_enabled.then(|| format!("{}/logout", config.path));
            async move {
                dashboard(
                    ctx,
                    v,
                    auth,
                    config,
                    widgets,
                    uri.path().to_string(),
                    logout_url,
                )
                .await
            }
        }
    };

    let mut dashboard_routes = Routes::new()
        .prefix(&config.path)
        .add("", get(dashboard))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            config.request_timeout,
        ))
        .layer(axum::middleware::from_fn_with_state(
            crate::error::ErrorPageContext::from_config(&config),
            crate::error::html_error_pages,
        ));
    if config.rate_limit.is_some() {
        dashboard_routes = dashboard_routes.layer(Extension(config.rate_limiter.clone()));
    }
    if login_enabled {
        dashboard_routes = dashboard_routes.layer(Extension(crate::auth::LoginPath(format!(
            "{}/login",
            config.path
        ))));
    }
    if let Some(access) = &access {
        dashboard_routes = dashboard_routes.layer(Extension(access.clone()));
    }
    dashboard_routes =
        dashboard_routes.layer(axum::middleware::from_fn(crate::csrf::same_origin_guard));

    let mut routes = routes.add_route(dashboard_routes);

    // The vendored HTMX script is public library content: it carries no
    // panel data, so it is served without authentication (like a static
    // file) and with immutable caching under its versioned URL.
    routes = routes.add_route(
        Routes::new()
            .prefix(&config.path)
            .add(&format!("/{}", views::HTMX_ASSET_PATH), get(htmx_asset))
            .add(&format!("/{}", views::ALPINE_ASSET_PATH), get(alpine_asset))
            .add(
                &format!("/{}", views::RICH_TEXT_ASSET_PATH),
                get(rich_text_asset),
            )
            .add("/assets/fonts/{file}", get(font_asset))
            .add("/assets/brand/{file}", get(brand_asset)),
    );

    if let Some(authenticator) = panel.authenticator.clone() {
        routes = routes.add_route(crate::auth::login_routes(config.clone(), authenticator));
        routes = routes.add_route(
            Routes::new()
                .prefix(&config.path)
                .add("/logout", post(crate::auth::logout))
                .layer(axum::middleware::from_fn(crate::csrf::same_origin_guard))
                .layer(Extension(config.clone())),
        );
    }

    for resource in panel.resources {
        let mut group = crate::routes::resource_routes(
            config.clone(),
            resource,
            panel.audit.clone(),
            login_enabled,
        );
        if let Some(access) = &access {
            group = group.layer(Extension(access.clone()));
        }
        group = group.layer(axum::middleware::from_fn(crate::csrf::same_origin_guard));
        routes = routes.add_route(group);
    }
    for page in panel.pages {
        let mut group = crate::routes::page_routes(config.clone(), page, login_enabled);
        if let Some(access) = &access {
            group = group.layer(Extension(access.clone()));
        }
        group = group.layer(axum::middleware::from_fn(crate::csrf::same_origin_guard));
        routes = routes.add_route(group);
    }

    routes
}

/// Serve a vendored font file embedded in the crate. Only the bundled
/// IBM Plex Sans file exists; anything else is a plain 404.
async fn font_asset(Path(file): Path<String>) -> Response {
    if file != views::FONT_FILE {
        return StatusCode::NOT_FOUND.into_response();
    }
    (
        [
            (header::CONTENT_TYPE, "font/woff2"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        views::FONT_WOFF2,
    )
        .into_response()
}

/// Serve a bundled brand image (monogram or locomotive tile).
async fn brand_asset(Path(file): Path<String>) -> Response {
    let bytes = match file.as_str() {
        views::BRAND_MONOGRAM => views::BRAND_MONOGRAM_PNG,
        views::BRAND_TILE => views::BRAND_TILE_PNG,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        bytes,
    )
        .into_response()
}

/// Serve the vendored HTMX script embedded in the crate.
async fn htmx_asset() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        views::HTMX_JS,
    )
        .into_response()
}

/// Serve the vendored Alpine.js script embedded in the crate.
async fn alpine_asset() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        views::ALPINE_JS,
    )
        .into_response()
}

/// Serve the rich text editor bundle (not immutable: the bundle has no
/// version segment in its URL).
async fn rich_text_asset() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        views::RICH_TEXT_JS,
    )
        .into_response()
}

/// Panel dashboard handler: requires an authenticated principal, renders the
/// layout with every registered widget (isolated failures, bounded by each
/// widget's timeout).
async fn dashboard(
    ctx: AppContext,
    v: TeraView,
    auth: PanelAuth,
    panel: Arc<PanelConfig>,
    widgets: Arc<Vec<Arc<dyn WidgetOps>>>,
    current_path: String,
    logout_url: Option<String>,
) -> AdminResult<Response> {
    let panel_ctx = PanelContext::new(panel, auth.claims)
        .with_current_path(current_path)
        .with_logout_url(logout_url);
    let mut rendered = Vec::new();

    for widget in widgets.iter() {
        let html = match tokio::time::timeout(widget.timeout(), widget.render(&ctx.db)).await {
            Ok(Ok(html)) => html,
            Ok(Err(err)) => {
                tracing::error!(widget = widget.title(), error = %err, "widget failed to render");
                "<p role=\"alert\">This widget failed to render.</p>".to_string()
            }
            Err(_) => {
                tracing::warn!(widget = widget.title(), "widget timed out");
                "<p role=\"alert\">This widget timed out.</p>".to_string()
            }
        };
        rendered.push(WidgetRender {
            title: widget.title().to_string(),
            width: widget.width(),
            html,
        });
    }

    let mut data = panel_ctx.view_data();
    data["widgets"] = serde_json::json!(rendered);
    views::render_template(&v, views::DASHBOARD_TEMPLATE, data)
}
