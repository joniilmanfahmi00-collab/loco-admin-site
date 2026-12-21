//! New column/field types (M6): select + hint form controls, ARIA error
//! wiring, numeric/datetime/link table cells.

use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, Set};
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn order_form_renders_select_with_options_and_hint() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .get("/admin/orders/new")
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains(r#"<select id="f-status""#), "got: {body}");
        assert!(
            body.contains(r#"<option value="paid">Paid</option>"#),
            "got: {body}"
        );
        assert!(
            body.contains(r#"id="f-status-hint""#)
                && body.contains("Lifecycle stage of the order."),
            "hint must render and be associated, got: {body}"
        );
        assert!(
            body.contains(r#"aria-describedby="f-status-hint""#),
            "got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn lists_render_number_datetime_and_link_cells() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let now = chrono::Utc::now().into();
        let post = posts::ActiveModel {
            title: Set(Some("Typed columns".to_string())),
            published: Set(Some(true)),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(&ctx.db)
        .await
        .expect("seed insert should succeed");

        // Posts: title is a link to the detail page; created is a datetime.
        let res = request
            .get("/admin/posts")
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains(&format!(
                r#"<a href="/admin/posts/{}">Typed columns</a>"#,
                post.id
            )),
            "title must link to the detail page, got: {body}"
        );
        assert!(body.contains("Created"), "got: {body}");
        assert!(
            !body.contains("ChronoDateTime"),
            "timestamps must be formatted, not debug-printed, got: {body}"
        );

        // Orders: the total column is numeric (right-aligned cells).
        let res = request.get("/admin/orders").add_header(header, value).await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        assert!(
            res.text().contains("cell-number"),
            "numeric column must render, got: {}",
            res.text()
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn validation_errors_are_wired_to_their_fields() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // Post without the required title re-renders the form with errors.
        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .form(&serde_json::json!({ "body": "no title here" }))
            .await;

        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains(r#"aria-invalid="true""#), "got: {body}");
        assert!(
            body.contains(r#"aria-describedby="f-title-error""#),
            "got: {body}"
        );
        assert!(body.contains(r#"id="f-title-error""#), "got: {body}");
        assert!(
            body.contains(r##"href="#f-title""##),
            "error summary must link to the field, got: {body}"
        );
    })
    .await;
}
