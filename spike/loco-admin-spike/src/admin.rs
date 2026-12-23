//! Admin panel composition for the spike application.

use async_trait::async_trait;
use loco_rs::app::AppContext;
use loco_rs::controller::views::engines::TeraView;
use loco_rs::prelude::*;
use sea_orm::{EntityTrait, PaginatorTrait, QueryFilter, QueryOrder};

use loco_admin::{
    ActivityFeed, AdminError, AdminResult, Audit, AuditEvent, BelongsToMany, CategoryChart, Form,
    FormField, HasOne, NavItem, PageOps, Panel, PanelConfig, PanelContext, RecentRecords,
    RecordsOverTime, SeaOrmResource, StatisticCard, Table, TableColumn, WidgetOps, WidgetWidth,
};

use crate::models::_entities::{
    audit_logs, customers, orders, post_tags, posts, settings, tags, user_profiles, users,
};

/// Minimal HTML escaping for widget output.
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// The application's admin panel: navigation, dashboard widgets, the `posts`
/// resource, and a custom `reports` page.
pub fn panel() -> Panel {
    Panel::new(
        PanelConfig::new("Loco Admin")
            .path("/admin")
            .request_timeout(std::time::Duration::from_secs(5))
            .add_nav(NavItem::new("Dashboard", "/admin").icon("layout-dashboard"))
            .add_nav(NavItem::new("Posts", "/admin/posts").icon("file-text"))
            .add_nav(NavItem::new("Orders", "/admin/orders").icon("shopping-bag"))
            .add_nav(NavItem::new("Customers", "/admin/customers").icon("users"))
            .add_nav(NavItem::new("Users", "/admin/users").icon("user"))
            .add_nav(NavItem::new("Tags", "/admin/tags").icon("tag"))
            .add_nav(NavItem::new("Activity", "/admin/activity").icon("activity"))
            .add_nav(NavItem::new("Settings", "/admin/settings").icon("settings"))
            .add_nav(NavItem::new("Reports", "/admin/reports").icon("bar-chart")),
    )
    .audit(DbAudit)
    .authenticator(UserAuthenticator)
    .access(AdminRoleAccess)
    .widget(StatisticCard::<posts::Entity>::new("Posts"))
    .widget(StatisticCard::<users::Entity>::new("Users"))
    .widget(
        RecentRecords::<posts::Entity>::new("Recent posts", posts::Column::Id).columns(
            Table::new()
                .column(TableColumn::badge(posts::Column::Id, "ID"))
                .column(TableColumn::text(posts::Column::Title, "Title")),
        ),
    )
    .widget(
        CategoryChart::<posts::Entity>::new("Posts by status", posts::Column::Published)
            .value_label("true", "Published")
            .value_label("false", "Draft"),
    )
    .widget(RecordsOverTime::<posts::Entity>::new(
        "Posts per month",
        posts::Column::CreatedAt,
    ))
    .widget(
        ActivityFeed::<audit_logs::Entity>::new("Recent activity", audit_logs::Column::CreatedAt)
            .headline(audit_logs::Column::Action)
            .meta(vec![
                audit_logs::Column::Resource,
                audit_logs::Column::Outcome,
            ]),
    )
    .resource(posts_resource())
    .resource(orders_resource())
    .resource(customers_resource())
    .resource(users_resource())
    .resource(tags_resource())
    .resource(settings_resource())
    .widget(AnnouncementWidget)
    .page(ActivityLogPage)
    .page(ReportsPage)
    .page(SlowPage)
}

/// Key/value application settings, editable through the panel. The
/// `announcement` setting is shown on the dashboard by
/// [`AnnouncementWidget`], so edits are visible immediately.
fn settings_resource() -> SeaOrmResource<settings::Entity> {
    SeaOrmResource::new("settings", "Settings", settings::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::text(settings::Column::Key, "Key").sortable())
                .column(TableColumn::text(settings::Column::Value, "Value")),
        )
        .search(vec![settings::Column::Key])
        .form(
            Form::new()
                .field(
                    FormField::text(settings::Column::Key, "Key")
                        .required()
                        .hint("Unique name, for example announcement."),
                )
                .field(FormField::textarea(settings::Column::Value, "Value")),
        )
}

/// Dashboard widget rendering the `announcement` setting, when set.
pub struct AnnouncementWidget;

#[async_trait]
impl WidgetOps for AnnouncementWidget {
    fn title(&self) -> &str {
        "Announcement"
    }

    fn width(&self) -> WidgetWidth {
        WidgetWidth::Full
    }

    async fn render(&self, db: &DatabaseConnection) -> AdminResult<String> {
        let setting = settings::Entity::find()
            .filter(settings::Column::Key.eq("announcement"))
            .one(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        let text = setting
            .and_then(|row| row.value)
            .filter(|value| !value.trim().is_empty());
        Ok(match text {
            Some(text) => format!("<p class=\"announcement\">{}</p>", escape_html(text.trim())),
            None => "<p class=\"muted\">No announcement set.</p>".to_string(),
        })
    }
}

/// Custom page: the panel's audit trail (newest first, bounded).
pub struct ActivityLogPage;

#[async_trait]
impl PageOps for ActivityLogPage {
    fn slug(&self) -> &str {
        "activity"
    }

    fn label(&self) -> &str {
        "Activity log"
    }

    async fn render(
        &self,
        app: &AppContext,
        view: &TeraView,
        panel: &PanelContext,
    ) -> AdminResult<Response> {
        let rows = audit_logs::Entity::find()
            .order_by_desc(audit_logs::Column::CreatedAt)
            .limit(50)
            .all(&app.db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        let mut data = panel.view_data();
        let dash = |value: &Option<String>| value.clone().unwrap_or_else(|| "-".to_string());
        data["events"] = serde_json::json!(rows
            .iter()
            .map(|row| serde_json::json!({
                "actor": dash(&row.actor_pid),
                "action": dash(&row.action),
                "resource": dash(&row.resource),
                "record_id": dash(&row.record_id),
                "outcome": dash(&row.outcome),
                "created_at": row.created_at.to_string(),
            }))
            .collect::<Vec<_>>());
        loco_admin::views::render_template(view, "admin/activity.html", data)
    }
}

/// Sample resource: full CRUD over the `posts` entity with explicit columns
/// and fields - no schema introspection, no mass assignment.
fn posts_resource() -> SeaOrmResource<posts::Entity> {
    SeaOrmResource::new("posts", "Posts", posts::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::badge(posts::Column::Id, "ID"))
                .column(TableColumn::link(posts::Column::Title, "Title").sortable())
                .column(TableColumn::boolean(posts::Column::Published, "Published"))
                .column(TableColumn::rich_text(posts::Column::Body, "Body"))
                .column(TableColumn::datetime(posts::Column::CreatedAt, "Created")),
        )
        .search(vec![posts::Column::Title])
        .form(
            Form::new()
                .section("Content")
                .field(FormField::text(posts::Column::Title, "Title").required())
                .field(FormField::rich_text(posts::Column::Body, "Body"))
                .section("Publishing")
                .field(FormField::checkbox(posts::Column::Published, "Published"))
                .field(
                    FormField::multi_select(
                        posts::Column::Metadata,
                        "Labels",
                        vec![
                            ("featured", "Featured"),
                            ("urgent", "Urgent"),
                            ("archived", "Archived"),
                        ],
                    )
                    .hint("Stored as a JSON array; every value is checked server-side."),
                )
                .field(
                    FormField::repeater(posts::Column::LineItems, "Line items")
                        .fields(vec![
                            loco_admin::RepeaterField::text("label", "Label").required(),
                            loco_admin::RepeaterField::number("qty", "Quantity"),
                        ])
                        .max_items(5)
                        .hint("Repeatable group stored as a JSON array."),
                )
                .field(
                    FormField::file(posts::Column::Attachment, "Attachment")
                        .accept(vec![
                            loco_admin::UploadType::Png,
                            loco_admin::UploadType::Pdf,
                        ])
                        .max_size(1024)
                        .hint("PNG or PDF, up to 1 KiB in this demo."),
                ),
        )
        .belongs_to_many(
            BelongsToMany::<posts::Entity, tags::Entity, post_tags::Entity>::new(
                "tags",
                "Tags",
                post_tags::Column::PostId,
                post_tags::Column::TagId,
                tags::Column::Id,
                tags::Column::Name,
            )
            .columns(
                Table::new()
                    .column(TableColumn::badge(tags::Column::Id, "ID"))
                    .column(TableColumn::text(tags::Column::Name, "Name")),
            )
            .search(vec![tags::Column::Name])
            .record_path("/admin/tags")
            .allow_attach(),
        )
}

/// Custom non-CRUD page: aggregates over `posts` and renders them.
pub struct ReportsPage;

#[async_trait]
impl PageOps for ReportsPage {
    fn slug(&self) -> &str {
        "reports"
    }

    fn label(&self) -> &str {
        "Reports"
    }

    async fn render(
        &self,
        app: &AppContext,
        view: &TeraView,
        panel: &PanelContext,
    ) -> AdminResult<Response> {
        let total = posts::Entity::find()
            .count(&app.db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        let published = posts::Entity::find()
            .filter(posts::Column::Published.eq(true))
            .count(&app.db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;

        let mut data = panel.view_data();
        data["report"] = serde_json::json!({
            "total": total,
            "published": published,
            "draft": total.saturating_sub(published),
        });
        loco_admin::views::render_template(view, "admin/reports.html", data)
    }
}

/// Audit hook persisting events into the `audit_logs` table.
pub struct DbAudit;

#[async_trait]
impl Audit for DbAudit {
    async fn record(&self, db: &DatabaseConnection, event: &AuditEvent) {
        let now = chrono::Utc::now().into();
        let row = audit_logs::ActiveModel {
            actor_pid: Set(Some(event.actor_pid.clone())),
            action: Set(Some(event.action.as_str().to_string())),
            resource: Set(Some(event.resource.clone())),
            record_id: Set(event.record_id.clone()),
            outcome: Set(Some(event.outcome.as_str().to_string())),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };
        if let Err(err) = row.insert(db).await {
            // Audit failures must never fail the request (ADR: docs 08 §8.6).
            tracing::error!(error = %err, "failed to persist audit log");
        }
    }
}

/// Deliberately slow page used to validate the request timeout.
pub struct SlowPage;

#[async_trait]
impl PageOps for SlowPage {
    fn slug(&self) -> &str {
        "slow"
    }

    fn label(&self) -> &str {
        "Slow"
    }

    async fn render(
        &self,
        _app: &AppContext,
        _view: &TeraView,
        _panel: &PanelContext,
    ) -> AdminResult<Response> {
        tokio::time::sleep(std::time::Duration::from_secs(8)).await;
        Ok(axum::http::StatusCode::OK.into_response())
    }
}

/// A second panel: same building blocks, independent prefix and branding.
pub fn staff_panel() -> Panel {
    Panel::new(
        PanelConfig::new("Staff Area")
            .path("/staff")
            .theme("accent", "#7C3AED")
            .add_nav(NavItem::new("Dashboard", "/staff").icon("layout-dashboard"))
            .add_nav(NavItem::new("Reports", "/staff/reports").icon("bar-chart")),
    )
    .access(AdminRoleAccess)
    .page(ReportsPage)
}

/// Orders resource demonstrating the belongs-to relation manager.
fn orders_resource() -> SeaOrmResource<orders::Entity> {
    SeaOrmResource::new("orders", "Orders", orders::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::text(orders::Column::Id, "ID"))
                .column(TableColumn::number(orders::Column::Total, "Total").sortable())
                .column(TableColumn::badge(orders::Column::Status, "Status")),
        )
        .search(vec![orders::Column::Status])
        .form(
            Form::new()
                .section("Order details")
                .section_description("Amounts and lifecycle.")
                .field(FormField::number(orders::Column::Total, "Total").half())
                .field(
                    FormField::select(
                        orders::Column::Status,
                        "Status",
                        vec![
                            ("new", "New"),
                            ("paid", "Paid"),
                            ("shipped", "Shipped"),
                            ("cancelled", "Cancelled"),
                        ],
                    )
                    .hint("Lifecycle stage of the order.")
                    .half(),
                ),
        )
        .belongs_to(
            loco_admin::BelongsTo::<orders::Entity, customers::Entity>::new(
                "customer",
                "Customer",
                orders::Column::Customers,
                customers::Column::Id,
                customers::Column::Name,
            )
            .search(vec![customers::Column::Name, customers::Column::Email]),
        )
}

/// Customers resource demonstrating the has-many relation manager.
fn customers_resource() -> SeaOrmResource<customers::Entity> {
    SeaOrmResource::new("customers", "Customers", customers::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::text(customers::Column::Id, "ID"))
                .column(TableColumn::text(customers::Column::Name, "Name").sortable())
                .column(TableColumn::text(customers::Column::Email, "Email")),
        )
        .search(vec![customers::Column::Name, customers::Column::Email])
        .form(
            Form::new()
                .field(
                    FormField::text(customers::Column::Name, "Name")
                        .required()
                        .hint("The customer's full name."),
                )
                .field(FormField::email(customers::Column::Email, "Email")),
        )
        .has_many(
            loco_admin::HasMany::<customers::Entity, orders::Entity>::new(
                "orders",
                "Orders",
                orders::Column::Customers,
                orders::Column::Id,
                orders::Column::Status,
            )
            .columns(
                Table::new()
                    .column(TableColumn::text(orders::Column::Id, "ID"))
                    .column(TableColumn::text(orders::Column::Total, "Total"))
                    .column(TableColumn::badge(orders::Column::Status, "Status")),
            )
            .search(vec![orders::Column::Status])
            .record_path("/admin/orders")
            .allow_attach(),
        )
}

/// Tags resource: the related side of the posts many-to-many demo.
fn tags_resource() -> SeaOrmResource<tags::Entity> {
    SeaOrmResource::new("tags", "Tags", tags::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::text(tags::Column::Id, "ID"))
                .column(TableColumn::text(tags::Column::Name, "Name")),
        )
        .form(Form::new().field(FormField::text(tags::Column::Name, "Name").required()))
}

/// Users resource demonstrating the has-one relation manager.
fn users_resource() -> SeaOrmResource<users::Entity> {
    SeaOrmResource::new("users", "Users", users::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::text(users::Column::Id, "ID"))
                .column(TableColumn::text(users::Column::Email, "Email"))
                .column(TableColumn::text(users::Column::Name, "Name"))
                .column(TableColumn::badge(users::Column::Role, "Role")),
        )
        .search(vec![users::Column::Email, users::Column::Name])
        .form(
            Form::new()
                .field(FormField::text(users::Column::Name, "Name").required())
                .field(FormField::email(users::Column::Email, "Email"))
                .field(
                    FormField::select(
                        users::Column::Role,
                        "Role",
                        vec![
                            ("admin", "Admin"),
                            ("editor", "Editor"),
                            ("viewer", "Viewer"),
                        ],
                    )
                    .hint("Authorization level inside the admin panel."),
                ),
        )
        .has_one(
            HasOne::<users::Entity, user_profiles::Entity>::new(
                "profile",
                "Profile",
                user_profiles::Column::Users,
                user_profiles::Column::Id,
            )
            .columns(
                Table::new()
                    .column(TableColumn::text(user_profiles::Column::Bio, "Bio"))
                    .column(TableColumn::text(user_profiles::Column::Phone, "Phone")),
            )
            .form(
                Form::new()
                    .field(FormField::textarea(user_profiles::Column::Bio, "Bio").required())
                    .field(FormField::text(user_profiles::Column::Phone, "Phone")),
            ),
        )
}

/// Panel access: only users whose stored role is `admin`.
///
/// The role is read from the database on every request - never from JWT
/// claims - so a role change (for example `user:create` in a terminal) takes
/// effect on the principal's next request.
pub struct AdminRoleAccess;

#[async_trait]
impl loco_admin::PanelAccess for AdminRoleAccess {
    async fn can_access(
        &self,
        db: &DatabaseConnection,
        principal: &loco_rs::auth::jwt::UserClaims,
    ) -> bool {
        users::Model::find_by_pid(db, &principal.pid)
            .await
            .map(|user| user.role.as_deref() == Some("admin"))
            .unwrap_or(false)
    }
}

/// Panel login backed by the application's users model.
pub struct UserAuthenticator;

#[async_trait]
impl loco_admin::AdminAuthenticator for UserAuthenticator {
    async fn authenticate(
        &self,
        db: &DatabaseConnection,
        email: &str,
        password: &str,
    ) -> loco_admin::AdminResult<Option<String>> {
        match users::Model::find_by_email(db, email).await {
            Ok(user) if user.verify_password(password) => Ok(Some(user.pid.to_string())),
            _ => Ok(None),
        }
    }
}
