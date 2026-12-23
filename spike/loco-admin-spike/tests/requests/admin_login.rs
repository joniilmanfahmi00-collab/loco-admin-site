//! Panel login flow: public login page, cookie issuance, guard redirects,
//! and logout.

use loco_admin_spike::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn login_page_is_public() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/login").await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("Sign in"), "got: {body}");
        assert!(body.contains(r#"name="email""#));
        assert!(body.contains(r#"name="password""#));
        assert!(body.contains("login-card"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn login_sets_cookie_and_grants_access() {
    request::<App, _, _>(|request, ctx| async move {
        // Ensure the account exists (registers + verifies test@loco.com).
        prepare_data::init_user_login(&request, &ctx).await;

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
        assert!(cookie.starts_with("auth_token="), "got: {cookie}");
        assert!(cookie.contains("HttpOnly"), "got: {cookie}");
        assert!(cookie.contains("Secure"), "got: {cookie}");
        let token_pair = cookie.split(';').next().unwrap_or_default().to_string();

        let res = request
            .get("/admin")
            .add_header("cookie", token_pair)
            .add_header("hx-request", "true")
            .await;
        assert_eq!(
            res.status_code(),
            200,
            "the issued cookie must authenticate the panel, got: {}",
            res.text()
        );
        assert!(res.text().contains("Dashboard"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn login_rejects_wrong_password() {
    request::<App, _, _>(|request, ctx| async move {
        prepare_data::init_user_login(&request, &ctx).await;

        let res = request
            .post("/admin/login")
            .form(&serde_json::json!({ "email": "test@loco.com", "password": "wrong-password" }))
            .await;

        assert_eq!(res.status_code(), 401);
        assert!(
            res.headers().get("set-cookie").is_none(),
            "a failed login must not issue a cookie"
        );
        assert!(res.text().contains("Invalid email or password."));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn htmx_anonymous_request_gets_401() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin").add_header("hx-request", "true").await;
        assert_eq!(
            res.status_code(),
            401,
            "HTMX fragments answer 401 instead of redirecting"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn sign_out_control_is_rendered_and_logs_out() {
    request::<App, _, _>(|request, ctx| async move {
        prepare_data::init_user_login(&request, &ctx).await;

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
        let token_pair = cookie.split(';').next().unwrap_or_default().to_string();

        // The shell renders the sign-out control for panel-login sessions.
        let res = request
            .get("/admin")
            .add_header("cookie", token_pair.clone())
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        assert!(
            res.text().contains(r#"action="/admin/logout""#),
            "dashboard must render the sign-out form, got: {}",
            res.text()
        );

        // Using it clears the cookie and returns to the login page.
        let res = request
            .post("/admin/logout")
            .add_header("cookie", token_pair)
            .await;
        assert_eq!(res.status_code(), 303);
        let cookie = res
            .headers()
            .get("set-cookie")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(cookie.contains("Max-Age=0"), "got: {cookie}");
        assert!(cookie.contains("Secure"), "got: {cookie}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn logout_clears_cookie() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.post("/admin/logout").await;

        assert_eq!(res.status_code(), 303);
        let cookie = res
            .headers()
            .get("set-cookie")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(cookie.contains("Max-Age=0"), "got: {cookie}");
        assert!(cookie.contains("Secure"), "got: {cookie}");
        let location = res
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(location.contains("/admin/login"), "got: {location}");
    })
    .await;
}
