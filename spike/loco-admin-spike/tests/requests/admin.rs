//! Phase 1 validation: a protected admin panel mounted from the
//! `loco-admin` crate renders its layout for authenticated principals and
//! refuses anonymous access.

use loco_admin_spike::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn admin_panel_requires_authentication() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin").await;

        assert_eq!(
            res.status_code(),
            303,
            "anonymous browser access redirects to login, got: {}",
            res.text()
        );
        let location = res
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(
            location.contains("/admin/login"),
            "must redirect to the login page, got: {location}"
        );
        assert!(
            location.contains("next=/admin"),
            "login redirect keeps the requested page, got: {location}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admin_panel_renders_layout_for_authenticated_user() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request.get("/admin").add_header(header, value).await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains("Loco Admin"),
            "layout must render the panel name, got: {body}"
        );
        assert!(
            body.contains("Dashboard"),
            "dashboard content must render, got: {body}"
        );
        assert!(
            body.contains(&logged_in.user.pid.to_string()),
            "layout must show the authenticated principal, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admin_panel_rejects_invalid_token() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request
            .get("/admin")
            .add_header("authorization", "Bearer not-a-valid-token")
            .await;

        assert_eq!(
            res.status_code(),
            303,
            "invalid tokens are treated as anonymous"
        );
    })
    .await;
}
