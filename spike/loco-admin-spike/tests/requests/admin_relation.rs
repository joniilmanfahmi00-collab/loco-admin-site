//! Phase 5 validation: belongs-to relation manager (Priority 1).

use loco_admin_spike::{
    app::App,
    models::_entities::{customers, orders},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, PaginatorTrait, Set};
use serial_test::serial;

use super::prepare_data;

async fn seed_customer(
    ctx: &loco_rs::app::AppContext,
    name: &str,
    email: &str,
) -> customers::Model {
    let now = chrono::Utc::now().into();
    customers::ActiveModel {
        name: Set(Some(name.to_string())),
        email: Set(Some(email.to_string())),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .expect("customer seed should succeed")
}

async fn seed_order(ctx: &loco_rs::app::AppContext, customer_id: i64) -> orders::Model {
    let now = chrono::Utc::now().into();
    orders::ActiveModel {
        customers: Set(customer_id),
        total: Set(Some(42)),
        status: Set(Some("new".to_string())),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .expect("order seed should succeed")
}

#[tokio::test]
#[serial]
async fn relation_search_requires_authentication() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request
            .get("/admin/orders/relation/customer/search?q=a")
            .await;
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
async fn relation_search_finds_matching_customers() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        seed_customer(&ctx, "Alice Admin", "alice@example.com").await;
        seed_customer(&ctx, "Bob Buyer", "bob@example.com").await;

        let res = request
            .get("/admin/orders/relation/customer/search?q=alice")
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(body.contains("Alice Admin"), "got: {body}");
        assert!(
            !body.contains("Bob Buyer"),
            "search must filter, got: {body}"
        );
        assert!(
            body.contains("/relation/customer/select/"),
            "options must link to the select endpoint, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn relation_select_renders_hidden_input_and_preview() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let alice = seed_customer(&ctx, "Alice Admin", "alice@example.com").await;

        let res = request
            .get(&format!(
                "/admin/orders/relation/customer/select/{}",
                alice.id
            ))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(body.contains(r#"name="customers""#), "got: {body}");
        assert!(body.contains(&alice.id.to_string()), "got: {body}");
        assert!(body.contains("Alice Admin"), "preview label, got: {body}");
        assert!(
            !body.contains("Clear selection"),
            "required relation must not offer clearing, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn relation_select_unknown_record_is_not_found() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .get("/admin/orders/relation/customer/select/999999")
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn relation_clear_is_rejected_for_required_relation() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .get("/admin/orders/relation/customer/clear")
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 422);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn order_create_sets_relation_fk() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let alice = seed_customer(&ctx, "Alice Admin", "alice@example.com").await;

        let res = request
            .post("/admin/orders")
            .add_header(header, value)
            .form(&serde_json::json!({
                "total": "10",
                "status": "paid",
                "customers": alice.id.to_string(),
            }))
            .await;

        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let created = orders::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .expect("order should be persisted");
        assert_eq!(created.customers, alice.id);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn order_create_requires_relation() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/orders")
            .add_header(header, value)
            .form(&serde_json::json!({ "total": "10" }))
            .await;

        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        assert!(res.text().contains("Customer is required"));
        assert_eq!(orders::Entity::find().count(&ctx.db).await.unwrap(), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn order_edit_form_previews_selected_customer() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let alice = seed_customer(&ctx, "Alice Admin", "alice@example.com").await;
        let order = seed_order(&ctx, alice.id).await;

        let res = request
            .get(&format!("/admin/orders/{}/edit", order.id))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains("Alice Admin"),
            "edit form must preview the selected customer, got: {body}"
        );
        assert!(body.contains(r#"name="customers""#));
    })
    .await;
}
