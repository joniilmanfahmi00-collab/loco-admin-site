//! File uploads: multipart extraction, signature/size validation,
//! authorized download, clear, and text-value rejection.

use axum_test::multipart::{MultipartForm, Part};
use loco_admin_spike::{app::App, models::_entities::posts};
use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;

use super::prepare_data;

// A minimal PNG header (signature validation is magic-byte based).
const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj\n";

fn upload_form(title: &str, bytes: &[u8], file_name: &str, mime: &str) -> MultipartForm {
    MultipartForm::new().add_text("title", title).add_part(
        "attachment",
        Part::bytes(bytes.to_vec())
            .file_name(file_name)
            .mime_type(mime),
    )
}

async fn find_post(ctx: &loco_rs::app::AppContext, title: &str) -> Option<posts::Model> {
    posts::Entity::find()
        .filter(posts::Column::Title.eq(title))
        .one(&ctx.db)
        .await
        .expect("query should succeed")
}

#[tokio::test]
#[serial]
async fn upload_stores_a_generated_name_after_signature_check() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .multipart(upload_form("With file", PNG, "evil.html", "text/html"))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());

        let model = find_post(&ctx, "With file").await.expect("post must exist");
        let stored = model.attachment.expect("file name must be stored");
        assert!(stored.ends_with(".png"), "got: {stored}");
        assert!(
            !stored.contains("evil"),
            "client-supplied names are never used for storage, got: {stored}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn upload_rejects_undeclared_types_and_oversize_files() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // Valid WebP signature, but the field only accepts PNG and PDF.
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&[0, 0, 0, 0]);
        webp.extend_from_slice(b"WEBP");
        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .multipart(upload_form("Not allowed", &webp, "x.webp", "image/webp"))
            .await;
        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        assert!(
            res.text().contains("unsupported file type"),
            "got: {}",
            res.text()
        );
        assert!(find_post(&ctx, "Not allowed").await.is_none());

        // No known signature at all (HTML disguised as an image).
        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .multipart(upload_form("Fake image", b"<html>x", "x.png", "image/png"))
            .await;
        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        assert!(find_post(&ctx, "Fake image").await.is_none());

        // Over the field's 1 KiB demo limit (the signature is valid).
        let mut big = PNG.to_vec();
        big.extend(std::iter::repeat_n(0u8, 2_000));
        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .multipart(upload_form("Too big", &big, "big.png", "image/png"))
            .await;
        assert_eq!(res.status_code(), 422, "got: {}", res.text());
        assert!(res.text().contains("file exceeds"), "got: {}", res.text());
        assert!(find_post(&ctx, "Too big").await.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn empty_file_input_is_not_an_error() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        // Browsers submit an untouched file input as an empty part.
        let form = MultipartForm::new()
            .add_text("title", "No file chosen")
            .add_part(
                "attachment",
                Part::bytes(Vec::new()).file_name(String::new()),
            );
        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .multipart(form)
            .await;

        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "No file chosen")
            .await
            .expect("post must exist");
        assert!(model.attachment.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn plain_text_cannot_set_a_file_field() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .form(&serde_json::json!({ "title": "Sneaky", "attachment": "forged.png" }))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());

        let model = find_post(&ctx, "Sneaky").await.expect("post must exist");
        assert!(
            model.attachment.is_none(),
            "text values for file fields are discarded"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn download_is_authorized_and_sets_safe_headers() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .multipart(upload_form(
                "Download me",
                PDF,
                "doc.pdf",
                "application/pdf",
            ))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let stored = find_post(&ctx, "Download me")
            .await
            .expect("post must exist")
            .attachment
            .expect("file must be stored");
        let url = format!("/admin/posts/uploads/{stored}");

        // Authenticated: served with safe headers, PDFs as attachments.
        let res = request.get(&url).add_header(header, value).await;
        assert_eq!(res.status_code(), 200);
        let headers = res.headers();
        assert_eq!(
            headers.get("content-type").and_then(|v| v.to_str().ok()),
            Some("application/pdf")
        );
        assert_eq!(
            headers
                .get("x-content-type-options")
                .and_then(|v| v.to_str().ok()),
            Some("nosniff")
        );
        let disposition = headers
            .get("content-disposition")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(disposition.starts_with("attachment"), "got: {disposition}");

        // Anonymous browser requests are redirected to the login page.
        let res = request.get(&url).await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());

        // Names outside the generated pattern are not found.
        let res = request
            .get("/admin/posts/uploads/evil.exe")
            .add_header("cookie", "auth_token=x")
            .await;
        assert_ne!(res.status_code(), 200);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn clearing_a_file_field_sets_the_column_null() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .multipart(upload_form("Clearable file", PNG, "x.png", "image/png"))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Clearable file")
            .await
            .expect("post must exist");
        let old = model.attachment.clone().expect("file must be stored");

        let res = request
            .post(&format!("/admin/posts/{}", model.id))
            .add_header(header.clone(), value.clone())
            .form(&serde_json::json!({
                "title": "Clearable file",
                "attachment__clear": "1",
            }))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Clearable file")
            .await
            .expect("post must exist");
        assert!(model.attachment.is_none(), "clear must null the column");

        // The cleared file is removed from storage after the DB write.
        let res = request
            .get(&format!("/admin/posts/uploads/{old}"))
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 404, "a cleared file must be removed");
    })
    .await;
}

/// Number of files stored under the spike's posts upload prefix.
async fn stored_files(ctx: &loco_rs::app::AppContext) -> usize {
    ctx.storage
        .list(std::path::Path::new("admin-uploads/admin/posts"), false)
        .await
        .map(|entries| entries.len())
        .unwrap_or(0)
}

#[tokio::test]
#[serial]
async fn rejected_submissions_do_not_leave_stored_files() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);
        let before = stored_files(&ctx).await;

        // A valid file with the required title missing: the DB write fails.
        let form = MultipartForm::new().add_part(
            "attachment",
            Part::bytes(PNG.to_vec())
                .file_name("x.png")
                .mime_type("image/png"),
        );
        let res = request
            .post("/admin/posts")
            .add_header(header, value)
            .multipart(form)
            .await;
        assert_eq!(res.status_code(), 422, "got: {}", res.text());

        assert_eq!(
            stored_files(&ctx).await,
            before,
            "a rejected submission must not leave stored files behind"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn replacing_or_deleting_a_record_removes_its_files() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .multipart(upload_form("Owned file", PNG, "a.png", "image/png"))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Owned file").await.expect("post");
        let old = model.attachment.clone().expect("file must be stored");
        let old_url = format!("/admin/posts/uploads/{old}");
        let res = request
            .get(&old_url)
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200);

        // Replace the file: the old one only goes after the DB write.
        let res = request
            .post(&format!("/admin/posts/{}", model.id))
            .add_header(header.clone(), value.clone())
            .multipart(upload_form("Owned file", PDF, "b.pdf", "application/pdf"))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Owned file").await.expect("post");
        let new = model.attachment.clone().expect("file must be stored");
        assert_ne!(new, old, "a new upload must replace the old file");
        let res = request
            .get(&old_url)
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 404, "the replaced file must be removed");
        let new_url = format!("/admin/posts/uploads/{new}");
        let res = request
            .get(&new_url)
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 200, "the new file must be served");

        // Deleting the record removes its file too.
        let res = request
            .post(&format!("/admin/posts/{}/delete", model.id))
            .add_header(header.clone(), value.clone())
            .await;
        assert_eq!(res.status_code(), 303);
        let res = request.get(&new_url).add_header(header, value).await;
        assert_eq!(res.status_code(), 404, "a deleted record's file must go");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_failed_update_keeps_the_old_file_and_drops_the_new_one() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let res = request
            .post("/admin/posts")
            .add_header(header.clone(), value.clone())
            .multipart(upload_form("Kept file", PNG, "a.png", "image/png"))
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());
        let model = find_post(&ctx, "Kept file").await.expect("post");
        let old = model.attachment.clone().expect("file must be stored");
        let before = stored_files(&ctx).await;

        // A new file, but the required title is missing: nothing is written.
        let form = MultipartForm::new().add_part(
            "attachment",
            Part::bytes(PDF.to_vec())
                .file_name("b.pdf")
                .mime_type("application/pdf"),
        );
        let res = request
            .post(&format!("/admin/posts/{}", model.id))
            .add_header(header.clone(), value.clone())
            .multipart(form)
            .await;
        assert_eq!(res.status_code(), 422, "got: {}", res.text());

        assert_eq!(
            stored_files(&ctx).await,
            before,
            "the rejected new file must be removed"
        );
        let res = request
            .get(&format!("/admin/posts/uploads/{old}"))
            .add_header(header, value)
            .await;
        assert_eq!(res.status_code(), 200, "the current file must survive");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn bulk_deleting_records_removes_their_files() {
    request::<App, _, _>(|request, ctx| async move {
        let logged_in = prepare_data::init_user_login(&request, &ctx).await;
        let (header, value) = prepare_data::auth_header(&logged_in.token);

        let mut ids = Vec::new();
        let mut urls = Vec::new();
        for (title, name) in [("Bulk one", "one.png"), ("Bulk two", "two.png")] {
            let res = request
                .post("/admin/posts")
                .add_header(header.clone(), value.clone())
                .multipart(upload_form(title, PNG, name, "image/png"))
                .await;
            assert_eq!(res.status_code(), 303, "got: {}", res.text());
            let model = find_post(&ctx, title).await.expect("post");
            urls.push(format!(
                "/admin/posts/uploads/{}",
                model.attachment.clone().expect("file must be stored")
            ));
            ids.push(("ids", model.id.to_string()));
        }

        let res = request
            .post("/admin/posts/bulk-delete")
            .add_header(header.clone(), value.clone())
            .form(&ids)
            .await;
        assert_eq!(res.status_code(), 303, "got: {}", res.text());

        for url in urls {
            let res = request
                .get(&url)
                .add_header(header.clone(), value.clone())
                .await;
            assert_eq!(res.status_code(), 404, "bulk delete must remove {url}");
        }
    })
    .await;
}
