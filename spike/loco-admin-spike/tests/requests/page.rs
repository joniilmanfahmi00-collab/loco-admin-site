use loco_admin_spike::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

/// The server-side rendered root page.
///
/// This asserts the whole path end to end — route, `ViewEngine` extractor,
/// Tera lookup, i18n function — rather than just a 200. `tests/views` renders
/// the same template directly, but nothing connected it to a route, which is
/// exactly how the starter came to ship a template that no request could
/// reach.
#[tokio::test]
#[serial]
async fn can_get_home_page() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/").await;

        assert_eq!(res.status_code(), 200);
        assert!(
            res.text().contains("Hello World"),
            "expected the rendered view, got: {}",
            res.text()
        );
        assert!(
            res.text().contains("<html"),
            "full-page response must contain the page layout"
        );
    })
    .await;
}

/// The HTMX fragment endpoint returns a partial HTML document: same rendered
/// data, no page layout, so it can be swapped into an existing page.
#[tokio::test]
#[serial]
async fn can_get_home_fragment() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/hello-fragment").await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(
            body.contains("Hello World"),
            "expected the rendered fragment, got: {body}"
        );
        assert!(
            !body.contains("<html"),
            "fragment response must not contain a page layout, got: {body}"
        );
    })
    .await;
}
