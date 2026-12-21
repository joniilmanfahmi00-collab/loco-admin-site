//! Phase 0 validation of server middleware behavior:
//! forgery protection (CSRF) and static asset serving.

use loco_admin_spike::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

/// A POST that a browser sent from another site is refused by the
/// `forgery_protection` middleware (`header` mode, the default).
#[tokio::test]
#[serial]
async fn cross_site_post_is_refused() {
    request::<App, _, _>(|request, _ctx| async move {
        let payload = serde_json::json!({
            "email": "csrf@example.com",
            "password": "12341234"
        });

        let res = request
            .post("/api/auth/login")
            .add_header("sec-fetch-site", "cross-site")
            .json(&payload)
            .await;

        assert_eq!(
            res.status_code(),
            403,
            "cross-site POST must be refused, got: {}",
            res.text()
        );
        assert!(
            res.text().contains("cross_site_request"),
            "expected the forgery-protection error code, got: {}",
            res.text()
        );
    })
    .await;
}

/// The same POST marked as same-origin passes the middleware and reaches the
/// handler (which then rejects the bogus credentials on its own).
#[tokio::test]
#[serial]
async fn same_origin_post_reaches_handler() {
    request::<App, _, _>(|request, _ctx| async move {
        let payload = serde_json::json!({
            "email": "csrf@example.com",
            "password": "12341234"
        });

        let res = request
            .post("/api/auth/login")
            .add_header("sec-fetch-site", "same-origin")
            .json(&payload)
            .await;

        assert_ne!(
            res.status_code(),
            403,
            "same-origin POST must not be refused by forgery protection"
        );
    })
    .await;
}

/// Static assets are served by the host app under `/static`.
#[tokio::test]
#[serial]
async fn static_asset_is_served() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/static/image.png").await;
        assert_eq!(
            res.status_code(),
            200,
            "static asset should be served from assets/static"
        );
    })
    .await;
}
