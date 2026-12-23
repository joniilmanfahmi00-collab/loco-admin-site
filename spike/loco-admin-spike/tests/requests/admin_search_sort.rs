//! Resource list search/sorting (M1) and the record detail page (M2).

use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, Set};
use serial_test::serial;

use super::prepare_data;

async fn seed_post(ctx: &loco_rs::app::AppContext, title: &str) -> posts::Model {
    let now = chrono::Utc::now().into();
    posts::ActiveModel {
        title: Set(Some(title.to_string())),
        published: Set(Some(true)),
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
async fn search_filters_the_list_and_reports_the_filtered_total() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Alpha report").await;
        seed_post(&ctx, "Beta notes").await;

        let res = request
            .get("/admin/posts?q=Alpha")
            .add_header(header.clone(), value.clone())
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("Alpha report"), "got: {body}");
        assert!(!body.contains("Beta notes"), "got: {body}");
        assert!(body.contains("1 record(s)"), "got: {body}");

        // The HTMX fragment contract carries the same filtered result.
        let res = request
            .get("/admin/posts?q=Beta")
            .add_header(header, value)
            .add_header("hx-request", "true")
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("Beta notes"), "got: {body}");
        assert!(!body.contains("Alpha report"), "got: {body}");
        assert!(body.contains(r#"id="resource-search""#), "got: {body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn search_is_case_insensitive_and_matches_wildcards_literally() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Quarterly 100% done").await;
        seed_post(&ctx, "Under_score notes").await;
        seed_post(&ctx, "Plain title").await;

        // A different case matches the same row.
        let res = request
            .get("/admin/posts?q=QUARTERLY")
            .add_header(header.clone(), value.clone())
            .await;
        let body = res.text();
        assert!(body.contains("Quarterly 100% done"), "got: {body}");
        assert!(body.contains("1 record(s)"), "got: {body}");

        // % is literal, not a wildcard matching every row.
        let res = request
            .get("/admin/posts?q=100%25")
            .add_header(header.clone(), value.clone())
            .await;
        let body = res.text();
        assert!(body.contains("Quarterly 100% done"), "got: {body}");
        assert!(!body.contains("Plain title"), "got: {body}");
        assert!(body.contains("1 record(s)"), "got: {body}");

        // _ is literal too.
        let res = request
            .get("/admin/posts?q=Under_score")
            .add_header(header, value)
            .await;
        let body = res.text();
        assert!(body.contains("Under_score notes"), "got: {body}");
        assert!(!body.contains("Plain title"), "got: {body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn sorting_honors_only_allowlisted_columns() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_post(&ctx, "Alpha report").await;
        seed_post(&ctx, "Beta notes").await;

        // Title is declared sortable: descending puts Beta first.
        let res = request
            .get("/admin/posts?sort=title&dir=desc")
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        let beta = body.find("Beta notes").expect("beta must be listed");
        let alpha = body.find("Alpha report").expect("alpha must be listed");
        assert!(beta < alpha, "descending title order expected, got: {body}");
        assert!(body.contains(r#"aria-sort="descending""#), "got: {body}");

        // An undeclared sort key is ignored, not turned into SQL.
        let res = request
            .get("/admin/posts?sort=password&dir=desc")
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        let alpha = body.find("Alpha report").expect("alpha must be listed");
        let beta = body.find("Beta notes").expect("beta must be listed");
        assert!(
            alpha < beta,
            "unknown sort keys fall back to primary-key order, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn detail_page_shows_the_record_read_only() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let post = seed_post(&ctx, "Detail me").await;

        let res = request
            .get(&format!("/admin/posts/{}", post.id))
            .add_header(header.clone(), value.clone())
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("Detail me"), "got: {body}");
        assert!(
            body.contains(&format!("/admin/posts/{}/edit", post.id)),
            "detail must link to edit, got: {body}"
        );
        assert!(body.contains("Back to posts"), "got: {body}");
        // Read-only: the detail page itself contains no record form fields.
        assert!(
            !body.contains(r#"name="title""#),
            "detail must not render an edit form, got: {body}"
        );

        // Missing records 404 through the same handler.
        let res = request
            .get("/admin/posts/9999")
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 404, "got: {}", res.text());
    })
    .await;
}
