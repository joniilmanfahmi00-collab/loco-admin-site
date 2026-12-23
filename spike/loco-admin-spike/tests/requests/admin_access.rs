//! Panel access control (P0): a valid host JWT alone must not grant access
//! to the panel, and the stored role (not JWT claims) decides.

use loco_admin_spike::app::App;
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, ActiveValue, EntityTrait};
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn non_admin_is_denied_on_every_panel_route_group() {
    request::<App, _, _>(|request, ctx| async move {
        // Browser signup path: default role is `member`.
        let logged_in = prepare_data::init_member_login(&request, &ctx).await;
        assert_eq!(logged_in.user.role.as_deref(), Some("member"));
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        for path in [
            "/admin",
            "/admin/posts",
            "/admin/posts/export",
            "/admin/reports",
        ] {
            let res = request
                .get(path)
                .add_header(header.clone(), value.clone())
                .await;
            assert_eq!(res.status_code(), 403, "{path} must deny non-admins");
        }

        // HTMX fragments are denied too.
        let res = request
            .get("/admin/posts")
            .add_header(header, value)
            .add_header("hx-request", "true")
            .await;
        assert_eq!(res.status_code(), 403, "HTMX must deny non-admins");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admin_role_is_allowed() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        assert_eq!(logged_in.user.role.as_deref(), Some("admin"));
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        for path in ["/admin", "/admin/posts", "/admin/reports"] {
            let res = request
                .get(path)
                .add_header(header.clone(), value.clone())
                .await;
            assert_eq!(res.status_code(), 200, "{path} must allow admins");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn last_admin_cannot_be_deleted_from_the_panel() {
    request::<App, _, _>(|request, ctx| async move {
        // The logged-in principal is the only administrator.
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let single = request
            .post(&format!(
                "/admin/users/{}/delete",
                logged_user_id(&logged_in)
            ))
            .add_header(header.clone(), value.clone())
            .await;
        assert_ne!(single.status_code(), 303, "single delete must be refused");

        let bulk = request
            .post("/admin/users/bulk-delete")
            .add_header(header, value)
            .form(&serde_json::json!({ "ids": logged_user_id(&logged_in).to_string() }))
            .await;
        assert_ne!(bulk.status_code(), 303, "bulk delete must be refused");

        // The administrator still exists.
        let still = loco_admin_spike::models::_entities::users::Entity::find_by_id(logged_user_id(
            &logged_in,
        ))
        .one(&ctx.db)
        .await
        .expect("query");
        assert!(still.is_some(), "the last administrator must survive");
    })
    .await;
}

fn logged_user_id(logged_in: &super::prepare_data::LoggedInUser) -> i64 {
    logged_in.user.id
}

#[tokio::test]
#[serial]
async fn role_changes_take_effect_without_a_new_token() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_member_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let denied = request
            .get("/admin")
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(denied.status_code(), 403);

        // Promote in the database only - the JWT is unchanged.
        let mut active: loco_admin_spike::models::_entities::users::ActiveModel =
            logged_in.user.into();
        active.role = ActiveValue::Set(Some("admin".to_string()));
        active.update(&ctx.db).await.expect("role update");

        let allowed = request.get("/admin").add_header(header, value).await;
        assert_eq!(allowed.status_code(), 200);
    })
    .await;
}
