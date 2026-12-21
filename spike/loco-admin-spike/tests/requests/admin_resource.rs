//! Phase 2 validation: CRUD over a mounted resource, without handwritten
//! routes - list (full page + HTMX fragment), create, update, delete,
//! server-side validation and bounded pagination.

use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, PaginatorTrait, Set};
use serial_test::serial;

use super::prepare_data;

async fn seed_post(ctx: &loco_rs::app::AppContext, title: &str) -> posts::Model {
    let now = chrono::Utc::now().into();
    posts::ActiveModel {
        title: Set(Some(title.to_string())),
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
async fn admin_resource_requires_authentication() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/posts").await;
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

#[tokio::test]
#[serial]
async fn admin_resource_list_renders_rows_in_layout() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "First post").await;

        let res = request.get("/admin/posts").add_header(header, value).await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("First post"), "row must render, got: {body}");
        assert!(body.contains("<html"), "list page is a full page");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admin_resource_list_returns_bare_fragment_for_htmx() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Fragment post").await;

        let res = request
            .get("/admin/posts")
            .add_header(header, value)
            .add_header("hx-request", "true")
            .await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(body.contains("Fragment post"));
        assert!(
            body.contains("resource-table"),
            "fragment keeps its swap target"
        );
        assert!(
            !body.contains("<html"),
            "fragment must not contain the layout, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admin_resource_crud_round_trip() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // Create
        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({
                "title": "Created via admin",
                "body": "Body text",
                "published": "1"
            }))
            .await;
        assert_eq!(res.status_code(), 303, "create should redirect");

        let created = posts::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .expect("post should be persisted");
        assert_eq!(created.title.as_deref(), Some("Created via admin"));
        assert_eq!(created.published, Some(true));

        // Update
        let url = format!("/admin/posts/{}", created.id);
        let res = request
            .post(&url)
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "title": "Updated via admin" }))
            .await;
        assert_eq!(res.status_code(), 303, "update should redirect");

        let updated = posts::Entity::find_by_id(created.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .expect("post should still exist");
        assert_eq!(updated.title.as_deref(), Some("Updated via admin"));

        // Delete
        let url = format!("/admin/posts/{}/delete", created.id);
        let res = request.post(&url).add_header(header, value).await;
        assert_eq!(res.status_code(), 303, "delete should redirect");

        let count = posts::Entity::find().count(&ctx.db).await.unwrap();
        assert_eq!(count, 0, "record should be deleted");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admin_resource_create_validates_required_fields() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .form(&serde_json::json!({ "title": "" }))
            .await;

        assert_eq!(
            res.status_code(),
            422,
            "validation failure should not redirect, got: {}",
            res.text()
        );
        assert!(res.text().contains("Title is required"));
        let count = posts::Entity::find().count(&ctx.db).await.unwrap();
        assert_eq!(count, 0, "invalid input must not be persisted");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admin_resource_list_is_paginated() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        for i in 0..26 {
            seed_post(&ctx, &format!("Post {i}")).await;
        }

        let res = request
            .get("/admin/posts?page=2")
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(
            body.contains("Page 2 / 2"),
            "26 records at 25 per page span 2 pages, got: {body}"
        );
        assert!(body.contains("Post 25"), "page 2 holds the 26th record");
        assert!(!body.contains("Post 0<"), "page 2 must not repeat page 1");
    })
    .await;
}
