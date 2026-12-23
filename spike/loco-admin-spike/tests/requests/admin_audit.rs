//! Phase 4 validation: audit hooks record admin mutations.

use loco_admin_spike::{
    app::App,
    models::_entities::{audit_logs, posts, tags},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn mutations_are_audited() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // Create
        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "title": "Audited" }))
            .await;
        assert_eq!(res.status_code(), 303);

        let created = loco_admin_spike::models::_entities::posts::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .expect("post should exist");

        // Update
        let res = request
            .post(&format!("/admin/posts/{}", created.id))
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({ "title": "Audited again" }))
            .await;
        assert_eq!(res.status_code(), 303);

        // Delete
        let res = request
            .post(&format!("/admin/posts/{}/delete", created.id))
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 303);

        // Every mutation left an audit record attributed to the principal.
        let events = audit_logs::Entity::find().all(&ctx.db).await.unwrap();
        assert_eq!(events.len(), 3, "one audit row per mutation");
        let actions: Vec<&str> = events.iter().filter_map(|e| e.action.as_deref()).collect();
        assert!(actions.contains(&"create"));
        assert!(actions.contains(&"update"));
        assert!(actions.contains(&"delete"));

        let expected_pid = logged_in.user.pid.to_string();
        assert!(
            events
                .iter()
                .all(|e| e.actor_pid.as_deref() == Some(expected_pid.as_str())),
            "audit rows must carry the acting principal"
        );
        assert!(events
            .iter()
            .all(|e| e.outcome.as_deref() == Some("success")));
    })
    .await;
}

async fn seed_post(ctx: &loco_rs::app::AppContext, title: &str) -> posts::Model {
    let now = chrono::Utc::now().into();
    posts::ActiveModel {
        title: Set(Some(title.to_string())),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .expect("post seed should succeed")
}

async fn seed_tag(ctx: &loco_rs::app::AppContext, name: &str) -> tags::Model {
    let now = chrono::Utc::now().into();
    tags::ActiveModel {
        name: Set(Some(name.to_string())),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .expect("tag seed should succeed")
}

#[tokio::test]
#[serial]
async fn relation_mutations_are_audited() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let post = seed_post(&ctx, "Audited relations").await;
        let tag = seed_tag(&ctx, "audited-tag").await;

        // Attach and detach a many-to-many relation.
        let res = request
            .post(&format!(
                "/admin/posts/{}/relation/tags/attach/{}",
                post.id, tag.id
            ))
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let res = request
            .post(&format!(
                "/admin/posts/{}/relation/tags/detach/{}",
                post.id, tag.id
            ))
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());

        // Save the has-one related record.
        let res = request
            .post(&format!(
                "/admin/users/{}/relation/profile/save",
                logged_in.user.id
            ))
            .add_header(header, value)
            .form(&serde_json::json!({ "bio": "Audited bio", "phone": "+62 812" }))
            .await;
        assert_eq!(res.status_code(), 200, "got: {}", res.text());

        let events = audit_logs::Entity::find().all(&ctx.db).await.unwrap();
        assert_eq!(
            events.len(),
            3,
            "attach, detach and has-one save must each be audited"
        );
        assert!(events.iter().all(|e| e.action.as_deref() == Some("update")));
        assert!(events
            .iter()
            .all(|e| e.outcome.as_deref() == Some("success")));
    })
    .await;
}
