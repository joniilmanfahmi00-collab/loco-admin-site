//! Phase 4 validation: security behavior of the mounted admin routes.
//!
//! Covers the threat cases from `docs/11-security.md`: forgery protection on
//! admin mutations, XSS payload escaping, forged record identifiers, and
//! mass-assignment attempts.

use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{EntityTrait, PaginatorTrait};
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn cross_site_post_to_admin_is_refused() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .add_header("sec-fetch-site", "cross-site")
            .form(&serde_json::json!({ "title": "csrf" }))
            .await;

        assert_eq!(res.status_code(), 403);
        assert!(res.text().contains("cross_site_request"));
        assert_eq!(
            posts::Entity::find().count(&ctx.db).await.unwrap(),
            0,
            "cross-site request must not mutate"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn xss_payload_is_escaped_in_admin_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "title": "<script>alert(1)</script>" }))
            .await;
        assert_eq!(res.status_code(), 303);

        let res = request.get("/admin/posts").add_header(header, value).await;
        let body = res.text();
        assert!(
            body.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
            "payload must render escaped, got: {body}"
        );
        assert!(
            !body.contains("<script>alert(1)</script>"),
            "payload must never render raw, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn same_origin_browser_post_reaches_the_handler() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .add_header("sec-fetch-site", "same-origin")
            .form(&serde_json::json!({ "title": "same-origin post" }))
            .await;
        assert_eq!(
            res.status_code(),
            303,
            "a same-origin browser post must be accepted, got: {}",
            res.text()
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn cross_site_htmx_post_and_logout_are_refused() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // HTMX is no exception: a cross-site fragment request must not mutate.
        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .add_header("hx-request", "true")
            .add_header("sec-fetch-site", "cross-site")
            .form(&serde_json::json!({ "title": "htmx csrf" }))
            .await;
        assert_eq!(res.status_code(), 403, "got: {}", res.text());

        // Logout is state-changing too: a cross-site post must not clear the
        // session cookie.
        let res = request
            .post("/admin/logout")
            .add_header("sec-fetch-site", "cross-site")
            .await;
        assert_eq!(res.status_code(), 403);
        assert!(
            res.headers().get("set-cookie").is_none(),
            "cross-site logout must not touch the cookie"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn forged_record_identifiers_are_rejected() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // Non-numeric id for an integer-keyed resource: validation error, not
        // a panic or a 500.
        let res = request
            .get("/admin/posts/not-a-number/edit")
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 422, "got: {}", res.text());

        // Well-formed but unknown id: concealed as 404.
        let res = request
            .get("/admin/posts/999999/edit")
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn slow_page_is_bounded_by_request_timeout() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // The panel budget is 5s; the page sleeps 8s.
        let res = request.get("/admin/slow").add_header(header, value).await;

        assert_eq!(
            res.status_code(),
            408,
            "slow handler must be cut off by the request timeout"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn mass_assignment_extra_fields_are_ignored() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // `id` is not a declared form field: it must be ignored, not written.
        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .form(&serde_json::json!({ "title": "Mass", "id": "9999" }))
            .await;
        assert_eq!(res.status_code(), 303);

        let created = posts::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .expect("post should be created");
        assert_eq!(created.title.as_deref(), Some("Mass"));
        assert_ne!(created.id, 9999, "undeclared fields must not be assigned");
    })
    .await;
}
