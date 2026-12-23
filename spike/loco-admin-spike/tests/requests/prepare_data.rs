use axum::http::{HeaderName, HeaderValue};
use loco_admin_spike::{models::users, views::auth::LoginResponse};
use loco_rs::{app::AppContext, TestServer};
use sea_orm::{ActiveModelTrait, ActiveValue};

const USER_EMAIL: &str = "test@loco.com";
const USER_PASSWORD: &str = "1234";

pub struct LoggedInUser {
    pub user: users::Model,
    pub token: String,
}

/// Register, verify and log in a user, keeping the default `member` role.
pub async fn init_member_login(request: &TestServer, ctx: &AppContext) -> LoggedInUser {
    let register_payload = serde_json::json!({
        "name": "loco",
        "email": USER_EMAIL,
        "password": USER_PASSWORD
    });

    //Creating a new user
    request
        .post("/api/auth/register")
        .json(&register_payload)
        .await;
    let user = users::Model::find_by_email(&ctx.db, USER_EMAIL)
        .await
        .unwrap();

    let verify_payload = serde_json::json!({
        "token": user.email_verification_token,
    });

    request.post("/api/auth/verify").json(&verify_payload).await;

    let response = request
        .post("/api/auth/login")
        .json(&serde_json::json!({
            "email": USER_EMAIL,
            "password": USER_PASSWORD
        }))
        .await;

    let login_response: LoginResponse = serde_json::from_str(&response.text()).unwrap();

    LoggedInUser {
        user: users::Model::find_by_email(&ctx.db, USER_EMAIL)
            .await
            .unwrap(),
        token: login_response.token,
    }
}

/// Like [`init_member_login`], then promote the user to `admin` in the
/// database (most panel tests exercise administrator flows).
pub async fn init_user_login(request: &TestServer, ctx: &AppContext) -> LoggedInUser {
    let logged_in = init_member_login(request, ctx).await;
    let mut active: users::ActiveModel = logged_in.user.into();
    active.role = ActiveValue::Set(Some("admin".to_string()));
    let user = active.update(&ctx.db).await.unwrap();
    LoggedInUser {
        user,
        token: logged_in.token,
    }
}

pub fn auth_header(token: &str) -> (HeaderName, HeaderValue) {
    let auth_header_value = HeaderValue::from_str(&format!("Bearer {token}")).unwrap();

    (HeaderName::from_static("authorization"), auth_header_value)
}
