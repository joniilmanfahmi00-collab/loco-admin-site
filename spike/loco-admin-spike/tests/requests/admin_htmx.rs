//! Panel-served HTMX asset (ADR 0013): the vendored script must be reachable
//! without authentication, with a JavaScript content type and immutable
//! caching, and pages must reference it.

use loco_admin_spike::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn htmx_asset_is_served_anonymously_with_immutable_caching() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/assets/htmx-2.0.4.min.js").await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let content_type = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(
            content_type.contains("javascript"),
            "got content-type: {content_type}"
        );
        let cache = res
            .headers()
            .get("cache-control")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(cache.contains("immutable"), "got cache-control: {cache}");
        assert!(res.text().contains("htmx"), "body must be the HTMX library");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn bundled_font_is_served_anonymously() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/assets/fonts/ibm-plex-sans.woff2").await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let content_type = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(
            content_type.contains("font/woff2"),
            "got content-type: {content_type}"
        );

        let missing = request.get("/admin/assets/fonts/nope.woff2").await;
        assert_eq!(missing.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn brand_assets_are_served_anonymously() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request
            .get("/admin/assets/brand/mark-monogram-rail.png")
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let content_type = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(
            content_type.contains("image/png"),
            "got content-type: {content_type}"
        );

        let missing = request.get("/admin/assets/brand/nope.png").await;
        assert_eq!(missing.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn staff_panel_serves_its_own_htmx_asset() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/staff/assets/htmx-2.0.4.min.js").await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn dashboard_page_references_the_htmx_script() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request.get("/admin").add_header(header, value).await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        assert!(
            res.text()
                .contains(r#"src="/admin/assets/htmx-2.0.4.min.js""#),
            "dashboard must load HTMX, got: {}",
            res.text()
        );
    })
    .await;
}
