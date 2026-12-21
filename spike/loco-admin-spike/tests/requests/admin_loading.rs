//! Loading states (M3): skeleton overlays wired as HTMX indicators for
//! resource-list pagination/search/sort and related-list swaps, plus the
//! relation-search spinner.

use loco_admin_spike::{app::App, models::_entities::customers};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, Set};
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn resource_list_wires_the_skeleton_indicator() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request.get("/admin/posts").add_header(header, value).await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains(r#"id="resource-table-loading""#),
            "skeleton overlay must render, got: {body}"
        );
        assert!(
            body.contains(r##"hx-indicator="#resource-table-loading""##),
            "list controls must point at the skeleton, got: {body}"
        );
        assert!(body.contains("skeleton-row"), "got: {body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn related_lists_and_searches_wire_their_indicators() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let now = chrono::Utc::now().into();
        let customer = customers::ActiveModel {
            name: Set(Some("Loading Lisa".to_string())),
            email: Set(Some("lisa@example.com".to_string())),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(&ctx.db)
        .await
        .expect("customer seed should succeed");

        // The has-many section on the edit page carries its own skeleton.
        let res = request
            .get(&format!("/admin/customers/{}/edit", customer.id))
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains(r#"id="related-orders-loading""#),
            "got: {body}"
        );
        assert!(
            body.contains(r##"hx-indicator="#related-orders-loading""##),
            "got: {body}"
        );

        // The belongs-to search on the order form carries a spinner.
        let res = request
            .get("/admin/orders/new")
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("spinner"), "got: {body}");
        assert!(
            body.contains(r##"hx-indicator="#rel-customer-indicator""##),
            "got: {body}"
        );
    })
    .await;
}
