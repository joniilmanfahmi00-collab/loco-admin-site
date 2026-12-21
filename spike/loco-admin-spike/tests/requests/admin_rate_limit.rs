//! Per-credential rate limiting (ADR 0029): the default budget bounds
//! authenticated requests and answers 429 with Retry-After.

use loco_admin_spike::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn authenticated_requests_are_rate_limited() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let limit = loco_admin::RateLimit::default().max_requests as usize;

        for index in 0..limit {
            let res = request
                .get("/admin")
                .add_header(header.clone(), value.clone())
                .await;
            assert_eq!(res.status_code(), 200, "request {index} must pass");
        }

        let blocked = request.get("/admin").add_header(header, value).await;
        assert_eq!(blocked.status_code(), 429, "got: {}", blocked.text());
        assert!(
            blocked.headers().get("retry-after").is_some(),
            "429 responses must tell the client when to retry"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn changing_unrelated_cookie_does_not_reset_rate_limit() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let token = &logged_in.token;
        let limit = loco_admin::RateLimit::default().max_requests as usize;

        for index in 0..limit {
            let res = request
                .get("/admin")
                .add_header(
                    "cookie",
                    format!("auth_token={token}; unrelated=req-{index}"),
                )
                .await;
            assert_eq!(res.status_code(), 200, "request {index} must pass");
        }

        let blocked = request
            .get("/admin")
            .add_header(
                "cookie",
                format!("auth_token={token}; unrelated=brand-new-value"),
            )
            .await;
        assert_eq!(
            blocked.status_code(),
            429,
            "changing an unrelated cookie must not reset the rate limit: {}",
            blocked.text()
        );
    })
    .await;
}
