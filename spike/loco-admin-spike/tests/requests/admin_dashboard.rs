//! Phase 3 validation: dashboard widgets, theme tokens, and custom pages.

use loco_admin_spike::{
    app::App,
    models::_entities::{audit_logs, posts},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, Set};
use serial_test::serial;

use super::prepare_data;

async fn seed_post(ctx: &loco_rs::app::AppContext, title: &str, published: bool) -> posts::Model {
    let now = chrono::Utc::now().into();
    posts::ActiveModel {
        title: Set(Some(title.to_string())),
        published: Set(Some(published)),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .expect("seed insert should succeed")
}

#[tokio::test]
#[serial]
async fn dashboard_renders_widgets_and_theme() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Widget post A", false).await;
        seed_post(&ctx, "Widget post B", true).await;

        let res = request.get("/admin").add_header(header, value).await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        // Statistic widgets: 2 posts, 1 user (the logged-in one).
        assert!(
            body.contains(r#"stat-value">2<"#),
            "posts statistic must count 2, got: {body}"
        );
        assert!(
            body.contains(r#"stat-value">1<"#),
            "users statistic must count 1, got: {body}"
        );
        // Recent records widget.
        assert!(body.contains("Recent posts"));
        assert!(body.contains("Widget post A"));
        assert!(body.contains("Widget post B"));
        // The approved evergreen default reaches the layout (no override set).
        assert!(
            body.contains("--accent: #167A5B"),
            "default theme token must be applied, got: {body}"
        );
        // The dashboard destination is marked active in the sidebar shell.
        assert!(
            body.contains("sidebar-nav") && body.contains(r#"aria-current="page""#),
            "active navigation must be marked, got: {body}"
        );
        // Sidebar destinations carry Lucide icons beside their labels.
        assert!(
            body.contains("nav-icon") && body.contains(r#"<rect width="7" height="9""#),
            "sidebar must render Lucide icons, got: {body}"
        );
        // The light/dark/system theme toggle is part of the shell.
        assert!(
            body.contains("data-theme-toggle")
                && body.contains(r#"data-theme-value="dark""#)
                && body.contains("loco-admin-theme"),
            "theme toggle must be rendered, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn dashboard_renders_chart_and_activity_widgets() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Chart draft", false).await;
        seed_post(&ctx, "Chart published", true).await;
        let now: chrono::DateTime<chrono::FixedOffset> = chrono::Utc::now().into();
        audit_logs::ActiveModel {
            actor_pid: Set(Some("user-1".to_string())),
            action: Set(Some("create".to_string())),
            resource: Set(Some("posts".to_string())),
            record_id: Set(Some("1".to_string())),
            outcome: Set(Some("success".to_string())),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(&ctx.db)
        .await
        .expect("audit seed should succeed");

        let res = request.get("/admin").add_header(header, value).await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        // Category chart: both statuses with friendly labels and bars.
        assert!(body.contains("Posts by status"), "got: {body}");
        assert!(body.contains("bar-chart"), "got: {body}");
        assert!(body.contains("Published"), "got: {body}");
        assert!(body.contains("Draft"), "got: {body}");
        // Records over time: the current month bucket is labelled.
        assert!(body.contains("Posts per month"), "got: {body}");
        let month = chrono::Utc::now().format("%b %Y").to_string();
        assert!(
            body.contains(&format!("col-chart-label\">{month}")),
            "current month bucket {month} must render, got: {body}"
        );
        // Activity feed: the seeded audit event is the newest item.
        assert!(body.contains("Recent activity"), "got: {body}");
        assert!(body.contains("activity-title\">create"), "got: {body}");
        assert!(body.contains("just now"), "got: {body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn custom_page_renders_aggregates() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Draft post", false).await;
        seed_post(&ctx, "Published post", true).await;

        let res = request
            .get("/admin/reports")
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("Total posts: 2"), "got: {body}");
        assert!(body.contains("Published: 1"), "got: {body}");
        assert!(body.contains("Drafts: 1"), "got: {body}");
        assert!(
            body.contains("<html"),
            "custom page renders inside the layout"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn custom_page_requires_authentication() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/reports").await;
        assert_eq!(
            res.status_code(),
            303,
            "anonymous panel access redirects to login"
        );
        let location = res
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(location.contains("/admin/login"), "got: {location}");
    })
    .await;
}
