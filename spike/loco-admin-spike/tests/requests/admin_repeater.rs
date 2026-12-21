//! Repeater form field (ADR 0025): keyed submission, empty-row dropping,
//! per-cell validation, item cap, and edit echo-back.

use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;

use super::prepare_data;

async fn find_post(ctx: &loco_rs::app::AppContext, title: &str) -> Option<posts::Model> {
    posts::Entity::find()
        .filter(posts::Column::Title.eq(title))
        .one(&ctx.db)
        .await
        .expect("query should succeed")
}

#[tokio::test]
#[serial]
async fn repeater_stores_keyed_rows_as_json() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "title": "Repeater plain" }))
            .await;
        // A plain form still works (the repeater is optional).
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let plain = find_post(&ctx, "Repeater plain")
            .await
            .expect("plain post must exist");
        assert_eq!(plain.line_items, None);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .text(
                "title=Repeater post&line_items[u1][label]=Apples&line_items[u1][qty]=3\
                 &line_items[u2][label]=Pears&line_items[u3][label]=&line_items[u3][qty]=",
            )
            .content_type("application/x-www-form-urlencoded")
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());

        let model = find_post(&ctx, "Repeater post")
            .await
            .expect("post must exist");
        assert_eq!(
            model.line_items,
            Some(serde_json::json!([
                { "label": "Apples", "qty": "3" },
                { "label": "Pears" }
            ])),
            "rows keep their order and fully empty rows are dropped"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn repeater_reports_per_cell_errors() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .text("title=Bad repeater&line_items[u1][label]=&line_items[u1][qty]=many")
            .content_type("application/x-www-form-urlencoded")
            .await;

        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("Label is required"), "got: {body}");
        assert!(body.contains("must be a number"), "got: {body}");
        // The submitted values are echoed back for correction.
        assert!(body.contains(r#"value="many""#), "got: {body}");
        assert!(
            find_post(&ctx, "Bad repeater").await.is_none(),
            "nothing may be written on invalid rows"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn repeater_caps_the_item_count() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let mut body = "title=Too many rows".to_string();
        for index in 0..=5 {
            body.push_str(&format!("&line_items[r{index}][label]=Row {index}"));
        }
        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .text(body)
            .content_type("application/x-www-form-urlencoded")
            .await;

        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        assert!(
            res.text().contains("at most 5 items are allowed"),
            "got: {}",
            res.text()
        );
        assert!(find_post(&ctx, "Too many rows").await.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn edit_form_echoes_stored_rows() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .text("title=Echo rows&line_items[u1][label]=Apples&line_items[u1][qty]=3")
            .content_type("application/x-www-form-urlencoded")
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Echo rows").await.expect("post must exist");

        let res = request
            .get(&format!("/admin/posts/{}/edit", model.id))
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        // Stored rows are re-rendered with stable `stored-{index}` keys.
        assert!(
            body.contains(r#"name="line_items[stored-0][label]""#),
            "got: {body}"
        );
        assert!(body.contains(r#"value="Apples""#), "got: {body}");
        assert!(body.contains(r#"value="3""#), "got: {body}");
    })
    .await;
}
