//! Phase 5 validation: bulk actions, CSV export, multi-panel, cell kinds,
//! and flash messages.

use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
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
async fn bulk_delete_removes_selected_records() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let a = seed_post(&ctx, "A", false).await;
        seed_post(&ctx, "B", false).await;
        let c = seed_post(&ctx, "C", false).await;

        let res = request
            .post("/admin/posts/bulk-delete")
            .add_header(header, value)
            .form(&[("ids", a.id.to_string()), ("ids", c.id.to_string())])
            .await;

        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let remaining = posts::Entity::find().all(&ctx.db).await.unwrap();
        assert_eq!(remaining.len(), 1, "only the unselected record remains");
        assert_eq!(remaining[0].title.as_deref(), Some("B"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn bulk_delete_is_all_or_nothing() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let a = seed_post(&ctx, "A", false).await;

        // The second id does not exist: the whole batch must roll back.
        let res = request
            .post("/admin/posts/bulk-delete")
            .add_header(header, value)
            .form(&[("ids", a.id.to_string()), ("ids", 999_999.to_string())])
            .await;

        assert_eq!(res.status_code(), 404, "got: {}", res.text());
        let remaining = posts::Entity::find().all(&ctx.db).await.unwrap();
        assert_eq!(remaining.len(), 1, "the first record must not be deleted");
        assert_eq!(remaining[0].id, a.id);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn bulk_delete_is_bounded() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let pairs: Vec<(String, String)> = (0..51)
            .map(|i| ("ids".to_string(), i.to_string()))
            .collect();
        let res = request
            .post("/admin/posts/bulk-delete")
            .add_header(header, value)
            .form(&pairs)
            .await;

        assert_eq!(res.status_code(), 422);
        assert!(res.text().contains("at most"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn export_returns_bounded_csv() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Comma, quote \" post", true).await;

        let res = request
            .get("/admin/posts/export")
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        let content_type = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(content_type.contains("text/csv"), "got: {content_type}");

        let body = res.text();
        assert!(body.starts_with("ID,Title,Published"), "got: {body}");
        assert!(
            body.contains("\"Comma, quote \"\" post\""),
            "CSV fields must be quoted and escaped, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn export_fetches_every_row_across_keyset_batches() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // More rows than one keyset batch (500) to force a second batch.
        for i in 0..505 {
            seed_post(&ctx, &format!("Export row {i:03}"), false).await;
        }

        let res = request
            .get("/admin/posts/export")
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());

        let csv = res.text();
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 1 + 505, "header plus every row");
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.contains("Export row"))
                .count(),
            505,
            "no row may be skipped or repeated across batches"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn multiple_panels_serve_independently() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let admin = request
            .get("/admin")
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(admin.status_code(), 200);

        let staff = request.get("/staff").add_header(header, value).await;
        assert_eq!(staff.status_code(), 200, "got: {}", staff.text());
        let body = staff.text();
        assert!(body.contains("Staff Area"));
        assert!(
            body.contains("--accent: #7C3AED"),
            "second panel keeps its own branding, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn table_renders_badge_and_boolean_cells() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Visible", true).await;

        let res = request.get("/admin/posts").add_header(header, value).await;
        let body = res.text();
        assert!(body.contains("class=\"badge\""), "badge cell, got: {body}");
        assert!(body.contains("bool-yes"), "boolean cell, got: {body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn flash_message_is_shown_after_mutation() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "title": "Flashed" }))
            .await;
        assert_eq!(res.status_code(), 303);
        let location = res
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(
            location.contains("flash=created"),
            "redirect must carry the flash code, got: {location}"
        );

        let res = request
            .get("/admin/posts?flash=created")
            .add_header(header, value)
            .await;
        assert!(res.text().contains("Record created."));
    })
    .await;
}
