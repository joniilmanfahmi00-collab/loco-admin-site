//! Request-scoped context shared by panel handlers.
//!
//! A [`PanelContext`] carries exactly what a panel request needs: the panel
//! configuration and the authenticated principal. It is built per request
//! and dropped with it - nothing here outlives the request.

use std::sync::Arc;

use loco_rs::auth::jwt::UserClaims;

use crate::panel::PanelConfig;

/// Per-request admin panel context.
#[derive(Debug)]
pub struct PanelContext {
    panel: Arc<PanelConfig>,
    principal: UserClaims,
    current_path: Option<String>,
    logout_url: Option<String>,
}

impl PanelContext {
    /// Build a context for the current request.
    #[must_use]
    pub fn new(panel: Arc<PanelConfig>, principal: UserClaims) -> Self {
        Self {
            panel,
            principal,
            current_path: None,
            logout_url: None,
        }
    }

    /// Record the panel logout URL when the panel login page is enabled, so
    /// the layout can render a sign-out control. Stays `None` when the host
    /// application owns authentication (no panel logout route exists then).
    #[must_use]
    pub fn with_logout_url(mut self, logout_url: Option<String>) -> Self {
        self.logout_url = logout_url;
        self
    }

    /// Record the path of the current request so the layout can mark the
    /// active navigation destination. Without it, no item is marked active.
    #[must_use]
    pub fn with_current_path(mut self, path: impl Into<String>) -> Self {
        self.current_path = Some(path.into());
        self
    }

    /// The panel being served.
    #[must_use]
    pub fn panel(&self) -> &PanelConfig {
        &self.panel
    }

    /// The authenticated principal's public id.
    #[must_use]
    pub fn principal_pid(&self) -> &str {
        &self.principal.pid
    }

    /// The authenticated principal's claims.
    #[must_use]
    pub fn principal(&self) -> &UserClaims {
        &self.principal
    }

    /// Serialize the context for template rendering.
    ///
    /// Navigation items are enriched with an `active` flag: an item is
    /// active on an exact path match, or when the current path is nested
    /// below a non-dashboard item (e.g. `/admin/posts/1/edit` activates
    /// `/admin/posts` but never the dashboard at `/admin` itself).
    #[must_use]
    pub fn view_data(&self) -> serde_json::Value {
        let nav: Vec<serde_json::Value> = self
            .panel
            .nav
            .iter()
            .map(|item| {
                let active = self.current_path.as_deref().is_some_and(|current| {
                    current == item.href
                        || (item.href != self.panel.path
                            && current.starts_with(&format!("{}/", item.href)))
                });
                serde_json::json!({
                    "label": item.label,
                    "href": item.href,
                    "icon": item.icon,
                    "icon_svg": crate::navigation::icon_svg(item.icon.as_deref()),
                    "active": active,
                })
            })
            .collect();
        serde_json::json!({
            "panel": {
                "name": self.panel.name,
                "path": self.panel.path,
                "nav": nav,
            },
            "theme": self.panel.theme,
            "principal_pid": self.principal.pid,
            "logout_url": self.logout_url,
            "assets": {
                "htmx_url": format!("{}/{}", self.panel.path, crate::views::HTMX_ASSET_PATH),
                "alpine_url": format!("{}/{}", self.panel.path, crate::views::ALPINE_ASSET_PATH),
                "rich_text_url": format!("{}/{}", self.panel.path, crate::views::RICH_TEXT_ASSET_PATH),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navigation::NavItem;

    fn context(current_path: Option<&str>) -> PanelContext {
        let config = PanelConfig::new("Admin")
            .add_nav(NavItem::new("Dashboard", "/admin"))
            .add_nav(NavItem::new("Posts", "/admin/posts"));
        let claims: UserClaims = serde_json::from_value(serde_json::json!({
            "pid": "user-1",
            "exp": 0,
        }))
        .expect("test claims must deserialize");
        let ctx = PanelContext::new(Arc::new(config), claims);
        match current_path {
            Some(path) => ctx.with_current_path(path),
            None => ctx,
        }
    }

    fn active_labels(ctx: &PanelContext) -> Vec<String> {
        ctx.view_data()["panel"]["nav"]
            .as_array()
            .expect("nav must serialize as an array")
            .iter()
            .filter(|item| item["active"] == serde_json::json!(true))
            .map(|item| item["label"].as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>()
    }

    #[test]
    fn dashboard_is_active_only_on_the_panel_root() {
        assert_eq!(active_labels(&context(Some("/admin"))), vec!["Dashboard"]);
        assert!(active_labels(&context(Some("/admin/posts"))).contains(&"Posts".to_string()));
    }

    #[test]
    fn nested_paths_activate_their_resource_but_not_the_dashboard() {
        assert_eq!(
            active_labels(&context(Some("/admin/posts/1/edit"))),
            vec!["Posts"]
        );
    }

    #[test]
    fn no_current_path_means_no_active_item() {
        assert!(active_labels(&context(None)).is_empty());
    }

    #[test]
    fn logout_url_is_absent_until_enabled() {
        assert!(context(None).view_data()["logout_url"].is_null());
        let ctx = context(None).with_logout_url(Some("/admin/logout".to_string()));
        assert_eq!(ctx.view_data()["logout_url"], "/admin/logout");
    }
}
