//! Phase 5 validation: has-many relation manager (Priority 2).

use loco_admin_spike::{
    app::App,
    models::_entities::{customers, orders},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use serial_test::serial;

use super::prepare_data;

async fn seed_customer(ctx: &loco_rs::app::AppContext, name: &str) -> customers::Model {
    let now = chrono::Utc::now().into();
    customers::ActiveModel {
        name: Set(Some(name.to_string())),
        email: Set(Some(format!(
            "{}@example.com",
            name.to_lowercase().replace(' ', ".")
        ))),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .expect("customer seed should succeed")
}

async fn seed_order(
    ctx: &loco_rs::app::AppContext,
    customer_id: i64,
    status: &str,
) -> orders::Model {
    let now = chrono::Utc::now().into();
    orders::ActiveModel {
        customers: Set(customer_id),
        total: Set(Some(10)),
        status: Set(Some(status.to_string())),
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
async fn related_list_requires_authentication() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/customers/1/relation/orders/list").await;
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
async fn customer_edit_page_lists_related_orders() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let customer = seed_customer(&ctx, "Carol Client").await;
        seed_order(&ctx, customer.id, "shipped").await;

        let res = request
            .get(&format!("/admin/customers/{}/edit", customer.id))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains("Orders"),
            "related section title, got: {body}"
        );
        assert!(body.contains("shipped"), "related row, got: {body}");
        assert!(
            body.contains("Add existing orders..."),
            "attach search input, got: {body}"
        );
        assert!(
            body.contains("/admin/orders/"),
            "record path link, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn related_list_search_filters_rows() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let customer = seed_customer(&ctx, "Dana Data").await;
        seed_order(&ctx, customer.id, "paid").await;
        seed_order(&ctx, customer.id, "pending").await;

        let res = request
            .get(&format!(
                "/admin/customers/{}/relation/orders/list?q=paid",
                customer.id
            ))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(body.contains("paid"), "got: {body}");
        assert!(!body.contains("pending"), "search must filter, got: {body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn related_list_paginates() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let customer = seed_customer(&ctx, "Eve Eight").await;
        for _ in 0..26 {
            seed_order(&ctx, customer.id, "new").await;
        }

        let res = request
            .get(&format!(
                "/admin/customers/{}/relation/orders/list?page=2",
                customer.id
            ))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        assert!(
            res.text().contains("Page 2 / 2"),
            "26 records at 25 per page span 2 pages, got: {}",
            res.text()
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn attach_moves_existing_order_to_customer() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let target = seed_customer(&ctx, "Fay Found").await;
        let other = seed_customer(&ctx, "Gus Gone").await;
        let order = seed_order(&ctx, other.id, "moved").await;

        let res = request
            .post(&format!(
                "/admin/customers/{}/relation/orders/attach/{}",
                target.id, order.id
            ))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let updated = orders::Entity::find_by_id(order.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .expect("order should still exist");
        assert_eq!(updated.customers, target.id, "FK must point at the target");
        assert!(
            res.text().contains("moved"),
            "response must be the refreshed list, got: {}",
            res.text()
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn attach_search_excludes_already_attached_orders() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let customer = seed_customer(&ctx, "Hana Home").await;
        let other = seed_customer(&ctx, "Ivy Isol").await;
        let attached = seed_order(&ctx, customer.id, "attached-one").await;
        let free = seed_order(&ctx, other.id, "free-one").await;

        let res = request
            .get(&format!(
                "/admin/customers/{}/relation/orders/attach-search?q=",
                customer.id
            ))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(
            !body.contains(&format!("/attach/{}", attached.id)),
            "already-attached order must not be offered again, got: {body}"
        );
        assert!(
            body.contains(&format!("/attach/{}", free.id)),
            "unrelated order must be offered, got: {body}"
        );
    })
    .await;
}
