//! # Loco Admin
//!
//! Administration framework for [Loco.rs](https://loco.rs) applications.
//!
//! - Phase 1 (core foundation): panel configuration and registration, the
//!   panel request context, template/layout rendering, navigation, basic JWT
//!   authentication integration, and structured error handling.
//! - Phase 2 (resource MVP): explicit resource declarations, bounded list
//!   pages, create/edit forms with server-side validation, CRUD authorization,
//!   and HTMX fragment responses.
//! - Phase 3 (dashboard and customization): dashboard widgets with isolated,
//!   bounded rendering, custom pages, navigation, and theme tokens.

pub mod audit;
pub mod auth;
pub mod context;
pub mod csrf;
pub mod error;
pub mod gen;
pub mod navigation;
pub mod page;
pub mod panel;
pub mod rate_limit;
pub mod resource;
pub mod rich_text;
pub mod routes;
pub mod upload;
pub mod views;
pub mod widget;

pub use audit::{Audit, AuditAction, AuditEvent, AuditOutcome, NoopAudit};
pub use auth::{AdminAuthenticator, AllowAllPanelAccess, PanelAccess, DEFAULT_COOKIE_NAME};
pub use context::PanelContext;
pub use error::{AdminError, AdminResult};
pub use gen::{
    render_page, render_resource, write_output, AdminGenerateTask, GenColumn, GenKind, ResourceSpec,
};
pub use navigation::NavItem;
pub use page::{PageOps, TemplatePage};
pub use panel::{Panel, PanelConfig};
pub use rate_limit::{RateLimit, RateLimiter};
pub use resource::{
    Action, AllowAuthenticated, BelongsTo, BelongsToMany, FieldKind, FieldSpan, Form, FormField,
    FormInput, FormValues, HasMany, HasOne, ListQuery, OptionView, Policy, RelationConfigView,
    RepeaterField, ResourceOps, SeaOrmResource, SelectOption, Table, TableColumn,
};
pub use rich_text::{sanitize, RichTextPreset, SanitizedHtml};
pub use upload::{AdminForm, UploadType, UploadedFile};
pub use widget::{
    ActivityFeed, CategoryChart, RecentRecords, RecordsOverTime, StatisticCard, WidgetOps,
    WidgetWidth,
};
