//! Custom administration pages for workflows that do not fit CRUD.

use async_trait::async_trait;
use loco_rs::app::AppContext;
use loco_rs::auth::jwt::UserClaims;
use loco_rs::controller::views::engines::TeraView;
use loco_rs::prelude::*;

use crate::context::PanelContext;
use crate::error::AdminResult;
use crate::views;

/// A custom page mounted under the panel prefix.
#[async_trait]
pub trait PageOps: Send + Sync {
    /// URL slug, unique within the panel.
    fn slug(&self) -> &str;
    /// Display label.
    fn label(&self) -> &str;
    /// Whether `principal` may open the page. Defaults to any authenticated
    /// principal.
    fn can(&self, _principal: &UserClaims) -> bool {
        true
    }
    /// Render the response (full page or HTMX fragment).
    async fn render(
        &self,
        app: &AppContext,
        view: &TeraView,
        panel: &PanelContext,
    ) -> AdminResult<Response>;
}

/// A page that renders a host-registered Tera template with the panel
/// context as data.
pub struct TemplatePage {
    slug: String,
    label: String,
    template: String,
}

impl TemplatePage {
    /// Create a page rendering `template` (registered on the host's Tera).
    #[must_use]
    pub fn new(
        slug: impl Into<String>,
        label: impl Into<String>,
        template: impl Into<String>,
    ) -> Self {
        Self {
            slug: slug.into(),
            label: label.into(),
            template: template.into(),
        }
    }
}

#[async_trait]
impl PageOps for TemplatePage {
    fn slug(&self) -> &str {
        &self.slug
    }

    fn label(&self) -> &str {
        &self.label
    }

    async fn render(
        &self,
        _app: &AppContext,
        view: &TeraView,
        panel: &PanelContext,
    ) -> AdminResult<Response> {
        views::render_template(view, &self.template, panel.view_data())
    }
}
