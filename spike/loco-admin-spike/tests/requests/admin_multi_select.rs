//! Multi-value form input (ADR 0023): multi-select on a JSON column,
//! repeated-key rejection, echo-back, and HTMX repeated rendering.

use loco_admin_spike::{
    app::App,
    models::_entities::{posts, users},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;

use super::prepare_data;

const FORM: &str = "application/x-www-form-urlencoded";

async fn find_post(ctx: &loco_rs::app::AppContext, title: &str) -> Option<posts::Model> {
    posts::Entity::find()
        .filter(posts::Column::Title.eq(title))
        .one(&ctx.db)
        .await
        .expect("query should succeed")
}

#[tokio::test]
#[serial]
async fn multi_select_persists_allowed_values_deduped() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .text("title=Multi&metadata=featured&metadata=urgent&metadata=featured")
            .content_type(FORM)
            .await;

        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Multi").await.expect("post must exist");
        assert_eq!(
            model.metadata,
            Some(serde_json::json!(["featured", "urgent"])),
            "values must be stored once each, in submission order"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn multi_select_rejects_unknown_options() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .text("title=Bad&metadata=bogus")
            .content_type(FORM)
            .await;

        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        assert!(
            res.text().contains("invalid choice(s): bogus"),
            "got: {}",
            res.text()
        );
        assert!(
            find_post(&ctx, "Bad").await.is_none(),
            "nothing may be written on invalid options"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn empty_selection_clears_a_nullable_column() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .text("title=Clearable&metadata=featured")
            .content_type(FORM)
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Clearable").await.expect("post must exist");
        assert_eq!(model.metadata, Some(serde_json::json!(["featured"])));

        // Updating without any metadata key means "no boxes checked".
        let res = request
            .post(&format!("/admin/posts/{}", model.id))
            .add_header(header, value)
            .text("title=Clearable")
            .content_type(FORM)
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Clearable").await.expect("post must exist");
        assert_eq!(model.metadata, None, "empty selection clears the column");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn edit_form_echoes_saved_selections() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .text("title=Echo&metadata=featured&metadata=urgent")
            .content_type(FORM)
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Echo").await.expect("post must exist");

        let res = request
            .get(&format!("/admin/posts/{}/edit", model.id))
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains(r#"value="featured" checked"#), "got: {body}");
        assert!(body.contains(r#"value="urgent" checked"#), "got: {body}");
        assert!(body.contains(r#"value="archived">"#), "got: {body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn repeated_key_on_a_single_value_field_is_rejected() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .text("title=One&title=Two")
            .content_type(FORM)
            .await;

        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains("Title was submitted 2 times"),
            "ambiguous submissions must be explained, got: {body}"
        );
        assert!(find_post(&ctx, "One").await.is_none());
        assert!(find_post(&ctx, "Two").await.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn htmx_repeated_rendering_keeps_one_form() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let user = users::Entity::find()
            .one(&ctx.db)
            .await
            .expect("query should succeed")
            .expect("logged-in user must exist");

        // Two rejected HTMX submissions in a row: each response must carry
        // exactly one has-one form (outerHTML swap replaces, never appends).
        for _ in 0..2 {
            let res = request
                .post(&format!("/admin/users/{}/relation/profile/save", user.id))
                .add_header(header.clone(), value.clone())
                .add_header("hx-request", "true")
                .text("bio=first&bio=second")
                .content_type(FORM)
                .await;
            assert_eq!(res.status_code(), 422, "got: {}", res.text());
            let body = res.text();
            assert_eq!(
                body.matches(r#"id="related-one-profile""#).count(),
                1,
                "exactly one form must be rendered, got: {body}"
            );
            assert!(
                body.contains("was submitted 2 times"),
                "repeated key must be explained, got: {body}"
            );
        }
    })
    .await;
}
