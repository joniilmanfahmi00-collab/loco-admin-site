//! Phase 5 validation: many-to-many relation manager (Priority 4).

use loco_admin_spike::{
    app::App,
    models::_entities::{post_tags, posts, tags},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, PaginatorTrait, Set};
use serial_test::serial;

use super::prepare_data;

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
async fn related_list_requires_authentication() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/posts/1/relation/tags/list").await;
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
async fn post_edit_page_lists_tags_section() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let post = seed_post(&ctx, "Tagged post").await;

        let res = request
            .get(&format!("/admin/posts/{}/edit", post.id))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        let body = res.text();
        assert!(body.contains("Tags"), "section title, got: {body}");
        assert!(
            body.contains("Add existing tags..."),
            "attach search input, got: {body}"
        );
        assert!(body.contains("No tags yet."), "empty state, got: {body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn attach_links_tag_and_is_idempotent() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let post = seed_post(&ctx, "Post with tags").await;
        let tag = seed_tag(&ctx, "rust").await;

        for _ in 0..2 {
            let res = request
                .post(&format!(
                    "/admin/posts/{}/relation/tags/attach/{}",
                    post.id, tag.id
                ))
                .add_header(header.clone(), value.clone())
                .await;
            assert_eq!(res.status_code(), 200, "got: {}", res.text());
            assert!(
                res.text().contains("rust"),
                "response must be the refreshed list, got: {}",
                res.text()
            );
        }

        assert_eq!(
            post_tags::Entity::find().count(&ctx.db).await.unwrap(),
            1,
            "attaching twice must not duplicate pivot rows"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn detach_removes_the_link() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let post = seed_post(&ctx, "Post to detach").await;
        let tag = seed_tag(&ctx, "temp").await;

        let res = request
            .post(&format!(
                "/admin/posts/{}/relation/tags/attach/{}",
                post.id, tag.id
            ))
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200);

        let res = request
            .post(&format!(
                "/admin/posts/{}/relation/tags/detach/{}",
                post.id, tag.id
            ))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200, "got: {}", res.text());
        assert_eq!(
            post_tags::Entity::find().count(&ctx.db).await.unwrap(),
            0,
            "detach must delete the pivot row"
        );
        assert!(
            res.text().contains("No tags yet."),
            "list must return to the empty state, got: {}",
            res.text()
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn attach_search_excludes_linked_tags() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let post = seed_post(&ctx, "Search post").await;
        let linked = seed_tag(&ctx, "linked").await;
        let free = seed_tag(&ctx, "free").await;

        request
            .post(&format!(
                "/admin/posts/{}/relation/tags/attach/{}",
                post.id, linked.id
            ))
            .add_header(header.clone(), value.clone())
            .await;

        let res = request
            .get(&format!(
                "/admin/posts/{}/relation/tags/attach-search?q=",
                post.id
            ))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(
            !body.contains(&format!("/attach/{}", linked.id)),
            "already-linked tag must not be offered, got: {body}"
        );
        assert!(
            body.contains(&format!("/attach/{}", free.id)),
            "free tag must be offered, got: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn related_list_search_filters_rows() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let post = seed_post(&ctx, "Filtered post").await;
        let keep = seed_tag(&ctx, "keep-me").await;
        let drop = seed_tag(&ctx, "drop-me").await;
        for tag in [&keep, &drop] {
            request
                .post(&format!(
                    "/admin/posts/{}/relation/tags/attach/{}",
                    post.id, tag.id
                ))
                .add_header(header.clone(), value.clone())
                .await;
        }

        let res = request
            .get(&format!(
                "/admin/posts/{}/relation/tags/list?q=keep",
                post.id
            ))
            .add_header(header, value)
            .await;

        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(body.contains("keep-me"), "got: {body}");
        assert!(!body.contains("drop-me"), "search must filter, got: {body}");
    })
    .await;
}
