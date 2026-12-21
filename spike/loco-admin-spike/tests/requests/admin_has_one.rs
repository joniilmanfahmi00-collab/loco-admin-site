//! Phase 5 validation: has-one relation manager (Priority 3).

use loco_admin_spike::{app::App, models::_entities::user_profiles};
use loco_rs::testing::prelude::*;
use sea_orm::{EntityTrait, PaginatorTrait};
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn related_card_requires_authentication() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/users/1/relation/profile/card").await;
        assert_eq!(
            res.status_code(),
            303,
            "anonymous panel access redirects to login"
        );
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

#[tokio::test]
#[serial]
async fn edit_page_shows_empty_state_without_profile() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .get(&format!("/admin/users/{}/edit", logged_in.user.id))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(
            body.contains("Profile"),
            "has-one section title, got: {body}"
        );
        assert!(body.contains("No profile yet."), "empty state, got: {body}");
        assert!(
            body.contains("Create Profile"),
            "create action, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn save_creates_then_updates_the_profile() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let user_id = logged_in.user.id;

        let res = request
            .post(&format!("/admin/users/{user_id}/relation/profile/save"))
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "bio": "First bio", "phone": "+62 812" }))
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        assert!(
            res.text().contains("First bio"),
            "the card must show the new record, got: {}",
            res.text()
        );

        let profile = user_profiles::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .expect("profile should exist");
        assert_eq!(profile.users, user_id, "FK must point at the parent");
        assert_eq!(profile.bio.as_deref(), Some("First bio"));

        // Saving again edits the same record instead of creating a second one.
        let res = request
            .post(&format!("/admin/users/{user_id}/relation/profile/save"))
            .add_header(header, value)
            .form(&serde_json::json!({ "bio": "Updated bio", "phone": "+62 813" }))
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        assert!(res.text().contains("Updated bio"));

        assert_eq!(
            user_profiles::Entity::find().count(&ctx.db).await.unwrap(),
            1,
            "a one-to-one must never create a second related record"
        );
        let profile = user_profiles::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(profile.bio.as_deref(), Some("Updated bio"));
        assert_eq!(profile.phone.as_deref(), Some("+62 813"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn form_is_prefilled_and_reports_validation_errors() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let user_id = logged_in.user.id;

        // Empty form before a related record exists.
        let res = request
            .get(&format!("/admin/users/{user_id}/relation/profile/form"))
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200);
        assert!(res.text().contains("New Profile"), "got: {}", res.text());

        // A missing required field answers 422 with the form and the error.
        let res = request
            .post(&format!("/admin/users/{user_id}/relation/profile/save"))
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "bio": "", "phone": "+62 812" }))
            .await;
        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        assert!(res.text().contains("Bio is required"));
        assert_eq!(
            user_profiles::Entity::find().count(&ctx.db).await.unwrap(),
            0,
            "invalid input must not create a record"
        );

        // Create, then the form is prefilled for editing.
        request
            .post(&format!("/admin/users/{user_id}/relation/profile/save"))
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "bio": "Prefilled bio", "phone": "+62 812" }))
            .await;

        let res = request
            .get(&format!("/admin/users/{user_id}/relation/profile/form"))
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(body.contains("Edit Profile"), "got: {body}");
        assert!(body.contains("Prefilled bio"), "bio prefilled, got: {body}");
        assert!(
            body.contains(r#"value="+62 812""#),
            "phone prefilled, got: {body}"
        );
    })
    .await;
}
