//! Rich text fields (docs/16): server-side sanitization on write, escaped
//! tables, and raw sanitized rendering on the detail page.

use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;

use super::prepare_data;

const PAYLOAD: &str =
    "<p>Hello <strong>world</strong></p><script>alert(1)</script><img src=x onerror=alert(1)>";

#[tokio::test]
#[serial]
async fn rich_text_is_sanitized_on_write_and_rendered_safely() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "title": "Rich post", "body": PAYLOAD }))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());

        let model = posts::Entity::find()
            .filter(posts::Column::Title.eq("Rich post"))
            .one(&ctx.db)
            .await
            .expect("query should succeed")
            .expect("post must exist");
        let stored = model.body.expect("body must be stored");
        assert!(
            stored.contains("<p>Hello <strong>world</strong></p>"),
            "allowed markup must survive, got: {stored}"
        );
        assert!(!stored.contains("<script"), "got: {stored}");
        assert!(!stored.contains("onerror"), "got: {stored}");

        // The detail page renders the sanitized HTML raw.
        let res = request
            .get(&format!("/admin/posts/{}", model.id))
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains("<p>Hello <strong>world</strong></p>"),
            "detail must render rich text, got: {body}"
        );
        assert!(!body.contains("<script>alert(1)"), "got: {body}");

        // The list page shows plain text, never markup.
        let res = request.get("/admin/posts").add_header(header, value).await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains("Hello world"),
            "stripped text expected, got: {body}"
        );
        assert!(
            !body.contains("<p>Hello <strong>"),
            "list must not render markup, got: {body}"
        );
    })
    .await;
}
