//! HTML error pages for browser requests (H3), delete confirmations (H2),
//! and the sign-out control (H4).

use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, Set};
use serial_test::serial;

use super::prepare_data;

async fn login_cookie(request: &loco_rs::TestServer) -> String {
    let res = request
        .post("/admin/login")
        .form(&serde_json::json!({ "email": "test@loco.com", "password": "1234" }))
        .await;
    assert_eq!(res.status_code(), 303, "got: {}", res.text());
    let cookie = res
        .headers()
        .get("set-cookie")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    cookie.split(';').next().unwrap_or_default().to_string()
}

#[tokio::test]
#[serial]
async fn browser_request_gets_an_html_error_page() {
    request::<App, _, _>(|request, ctx| async move {
        prepare_data::init_user_login(&request, &ctx).await;
        let cookie = login_cookie(&request).await;

        let res = request
            .get("/admin/posts/9999/edit")
            .add_header("cookie", cookie)
            .add_header("accept", "text/html,application/xhtml+xml")
            .await;

        assert_eq!(res.status_code(), 404, "got: {}", res.text());
        let content_type = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(
            content_type.contains("text/html"),
            "got content-type: {content_type}"
        );
        let body = res.text();
        assert!(body.contains("Not found"), "got: {body}");
        assert!(body.contains("Go to Loco Admin"), "got: {body}");
        assert!(
            !body.contains(r#""error":"#),
            "browser must not receive the JSON error shape, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn non_browser_requests_keep_json_errors() {
    request::<App, _, _>(|request, ctx| async move {
        prepare_data::init_user_login(&request, &ctx).await;
        let cookie = login_cookie(&request).await;

        // No Accept: text/html -> JSON contract unchanged.
        let res = request
            .get("/admin/posts/9999/edit")
            .add_header("cookie", cookie.clone())
            .await;
        assert_eq!(res.status_code(), 404, "got: {}", res.text());
        assert!(res.text().contains("not_found"), "got: {}", res.text());

        // HTMX requests keep JSON even when the browser sends Accept: text/html.
        let res = request
            .get("/admin/posts/9999/edit")
            .add_header("cookie", cookie)
            .add_header("accept", "text/html")
            .add_header("hx-request", "true")
            .await;
        assert_eq!(res.status_code(), 404, "got: {}", res.text());
        assert!(res.text().contains("not_found"), "got: {}", res.text());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn resource_list_carries_confirmations_and_sign_out() {
    request::<App, _, _>(|request, ctx| async move {
        prepare_data::init_user_login(&request, &ctx).await;
        let cookie = login_cookie(&request).await;
        let now = chrono::Utc::now().into();
        posts::ActiveModel {
            title: Set(Some("Confirm me".to_string())),
            published: Set(Some(true)),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(&ctx.db)
        .await
        .expect("seed insert should succeed");

        let res = request
            .get("/admin/posts")
            .add_header("cookie", cookie)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains("data-confirm=\"Delete record"),
            "row delete must ask for confirmation, got: {body}"
        );
        assert!(
            body.contains("Delete the selected records?"),
            "bulk delete must ask for confirmation, got: {body}"
        );
        assert!(
            body.contains(r#"action="/admin/logout""#) && body.contains("Sign out"),
            "sign-out control must be rendered, got: {body}"
        );
    })
    .await;
}
