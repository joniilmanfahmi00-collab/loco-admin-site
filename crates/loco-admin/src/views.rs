//! Template registration and rendering for panel views.
//!
//! Templates are embedded in the crate (`assets/views/admin/`) and added to
//! the host application's Tera instance at startup via
//! [`register_templates`] - the host keeps owning the engine, per
//! `docs/decisions/0003-view-template-engine.md`.

use loco_rs::controller::views::engines::TeraView;
use loco_rs::prelude::*;
use tera::Tera;

use crate::error::{AdminError, AdminResult};

/// Base layout template name.
pub const LAYOUT_TEMPLATE: &str = "admin/layout.html";
/// Dashboard template name.
pub const DASHBOARD_TEMPLATE: &str = "admin/dashboard.html";
/// Resource list page template name.
pub const RESOURCE_LIST_TEMPLATE: &str = "admin/resource_list.html";
/// Bare table fragment for HTMX swaps.
pub const RESOURCE_TABLE_FRAGMENT: &str = "admin/fragments/resource_table.html";
/// Resource create/edit form template name.
pub const RESOURCE_FORM_TEMPLATE: &str = "admin/resource_form.html";
/// Read-only record detail template name.
pub const RESOURCE_DETAIL_TEMPLATE: &str = "admin/record_detail.html";
/// Relation search results fragment.
pub const RELATION_SEARCH_FRAGMENT: &str = "admin/fragments/relation_search.html";
/// Selected related-record fragment.
pub const RELATION_SELECTED_FRAGMENT: &str = "admin/fragments/relation_selected.html";
/// Related-records list fragment (has-many).
pub const RELATED_LIST_FRAGMENT: &str = "admin/fragments/related_list.html";
/// Related-records section wrapper (has-many).
pub const RELATED_SECTION_TEMPLATE: &str = "admin/fragments/related_section.html";
/// Attach-search results fragment (has-many).
pub const RELATED_ATTACH_SEARCH_FRAGMENT: &str = "admin/fragments/related_attach_search.html";
/// Related-record card fragment (has-one).
pub const RELATED_ONE_CARD_FRAGMENT: &str = "admin/fragments/related_one_card.html";
/// Create/edit form fragment (has-one).
pub const RELATED_ONE_FORM_FRAGMENT: &str = "admin/fragments/related_one_form.html";
/// Standalone login page.
pub const LOGIN_TEMPLATE: &str = "admin/login.html";
/// Shared CSS partial (included by layout and login).
pub const STYLES_TEMPLATE: &str = "admin/styles.html";
/// Theme bootstrap + toggle wiring (included in the head by layout and login).
pub const THEME_TEMPLATE: &str = "admin/theme.html";
/// Standalone HTML error page for browser requests.
pub const ERROR_TEMPLATE: &str = "admin/error.html";
/// Repeater row-management script (included by the layout).
pub const REPEATER_TEMPLATE: &str = "admin/repeater.html";

/// Vendored HTMX build (htmx.org, BSD Zero Clause License), served by the
/// panel itself at [`HTMX_ASSET_PATH`] so hosts need no static-file setup
/// (see `docs/decisions/0013-panel-served-htmx.md`).
pub const HTMX_JS: &str = include_str!("../assets/js/htmx.min.js");
/// Panel-relative URL of the vendored HTMX script (versioned for caching).
pub const HTMX_ASSET_PATH: &str = "assets/htmx-2.0.4.min.js";

/// Vendored Alpine.js build (alpinejs, MIT License), served by the panel at
/// [`ALPINE_ASSET_PATH`]; it powers local interactions such as repeater rows.
pub const ALPINE_JS: &str = include_str!("../assets/js/alpine.min.js");
/// Panel-relative URL of the vendored Alpine script (versioned for caching).
pub const ALPINE_ASSET_PATH: &str = "assets/alpine-3.14.9.min.js";

/// Rich text editor bundle (Tiptap adapter built with esbuild from
/// `assets/rich-text/`), served by the panel only on pages that need it.
pub const RICH_TEXT_JS: &str = include_str!("../assets/js/rich-text.min.js");
/// Panel-relative URL of the editor bundle.
pub const RICH_TEXT_ASSET_PATH: &str = "assets/rich-text.min.js";

/// Vendored IBM Plex Sans variable font (weights 400-700, SIL Open Font
/// License 1.1, see `assets/fonts/LICENSE-IBM-Plex.txt`), served by the
/// panel under `assets/fonts/` (see `docs/decisions/0020-bundled-font.md`).
pub const FONT_FILE: &str = "ibm-plex-sans.woff2";
/// The bundled font file bytes.
pub const FONT_WOFF2: &[u8] = include_bytes!("../assets/fonts/ibm-plex-sans.woff2");

/// Brand monogram (sidebar mark, favicon), served under `assets/brand/`.
pub const BRAND_MONOGRAM: &str = "mark-monogram-rail.png";
/// Brand locomotive tile (login mark), served under `assets/brand/`.
pub const BRAND_TILE: &str = "mark-locomotive-tile.png";
/// Monogram image bytes (transparent background, 96x96).
pub const BRAND_MONOGRAM_PNG: &[u8] = include_bytes!("../assets/brand/mark-monogram-rail.png");
/// Locomotive tile image bytes (128x128).
pub const BRAND_TILE_PNG: &[u8] = include_bytes!("../assets/brand/mark-locomotive-tile.png");

/// Percent-encode a string for use as one URL query value
/// (RFC 3986 unreserved characters are kept as-is).
fn url_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Plain text of an HTML fragment: tags removed, whitespace collapsed.
/// Display-only - the output is still escaped like any other text.
fn strip_tags(value: &str) -> String {
    let mut text = String::with_capacity(value.len());
    let mut in_tag = false;
    for character in value.chars() {
        match character {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(character),
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Register Loco Admin's embedded templates on `tera`.
///
/// Call this from the host application's view-engine initializer, inside
/// `TeraView::build_with_post_process`.
pub fn register_templates(tera: &mut Tera) -> tera::TeraResult<()> {
    // Tera 2 has no built-in urlencode filter; templates use it for
    // search/sort URLs, so the crate provides its own.
    tera.register_filter(
        "urlencode",
        |value: tera::StringInput, _: tera::Kwargs, _: &tera::State| {
            value.inherit_safety(url_encode(value.as_str()))
        },
    );
    // Rich text cells render as plain text in tables: strip the markup.
    tera.register_filter(
        "striptags",
        |value: tera::StringInput, _: tera::Kwargs, _: &tera::State| {
            value.inherit_safety(strip_tags(value.as_str()))
        },
    );
    tera.add_raw_templates(vec![
        (
            LAYOUT_TEMPLATE,
            include_str!("../assets/views/admin/layout.html"),
        ),
        (
            DASHBOARD_TEMPLATE,
            include_str!("../assets/views/admin/dashboard.html"),
        ),
        (
            RESOURCE_LIST_TEMPLATE,
            include_str!("../assets/views/admin/resource_list.html"),
        ),
        (
            RESOURCE_TABLE_FRAGMENT,
            include_str!("../assets/views/admin/fragments/resource_table.html"),
        ),
        (
            RESOURCE_FORM_TEMPLATE,
            include_str!("../assets/views/admin/resource_form.html"),
        ),
        (
            RESOURCE_DETAIL_TEMPLATE,
            include_str!("../assets/views/admin/record_detail.html"),
        ),
        (
            RELATION_SEARCH_FRAGMENT,
            include_str!("../assets/views/admin/fragments/relation_search.html"),
        ),
        (
            RELATION_SELECTED_FRAGMENT,
            include_str!("../assets/views/admin/fragments/relation_selected.html"),
        ),
        (
            RELATED_LIST_FRAGMENT,
            include_str!("../assets/views/admin/fragments/related_list.html"),
        ),
        (
            RELATED_SECTION_TEMPLATE,
            include_str!("../assets/views/admin/fragments/related_section.html"),
        ),
        (
            RELATED_ATTACH_SEARCH_FRAGMENT,
            include_str!("../assets/views/admin/fragments/related_attach_search.html"),
        ),
        (
            RELATED_ONE_CARD_FRAGMENT,
            include_str!("../assets/views/admin/fragments/related_one_card.html"),
        ),
        (
            RELATED_ONE_FORM_FRAGMENT,
            include_str!("../assets/views/admin/fragments/related_one_form.html"),
        ),
        (
            LOGIN_TEMPLATE,
            include_str!("../assets/views/admin/login.html"),
        ),
        (
            STYLES_TEMPLATE,
            include_str!("../assets/views/admin/styles.html"),
        ),
        (
            THEME_TEMPLATE,
            include_str!("../assets/views/admin/theme.html"),
        ),
        (
            ERROR_TEMPLATE,
            include_str!("../assets/views/admin/error.html"),
        ),
        (
            REPEATER_TEMPLATE,
            include_str!("../assets/views/admin/repeater.html"),
        ),
    ])
}

/// Render the standalone HTML error page used by the error-page middleware
/// (`crate::error::html_error_pages`). Rendering uses a private template
/// engine instance: the middleware runs outside any request's view engine.
///
/// `message` must already be safe to show (admin error messages never carry
/// internal details); it is still HTML-escaped by the template.
pub fn error_page_html(
    panel_name: &str,
    panel_path: &str,
    theme: &std::collections::HashMap<String, String>,
    status: u16,
    message: &str,
) -> String {
    static ENGINE: std::sync::OnceLock<Tera> = std::sync::OnceLock::new();
    let engine = ENGINE.get_or_init(|| {
        let mut tera = Tera::default();
        register_templates(&mut tera).expect("embedded templates must register");
        tera
    });
    let data = serde_json::json!({
        "panel": { "name": panel_name, "path": panel_path, "nav": [] },
        "theme": theme,
        "status": status,
        "message": message,
    });
    match tera::Context::from_serialize(&data)
        .map_err(|err| err.to_string())
        .and_then(|ctx| {
            engine
                .render(ERROR_TEMPLATE, &ctx)
                .map_err(|err| err.to_string())
        }) {
        Ok(html) => html,
        Err(err) => {
            tracing::error!(error = %err, "failed to render the admin error page");
            format!(
                "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>{status}</title></head><body><h1>{status}</h1><p>{}</p></body></html>",
                crate::widget::escape_html(message)
            )
        }
    }
}

/// Render `template` with `data` through the host's view engine.
pub fn render_template(
    v: &TeraView,
    template: &str,
    data: serde_json::Value,
) -> AdminResult<Response> {
    format::render()
        .view(v, template, data)
        .map_err(|err| AdminError::internal(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(template: &str, data: serde_json::Value) -> String {
        let mut tera = Tera::default();
        register_templates(&mut tera).expect("embedded templates must register");
        let context = tera::Context::from_serialize(&data).expect("view data must serialize");
        tera.render(template, &context)
            .expect("template must render with panel view data")
    }

    #[test]
    fn login_template_renders_the_panel_form() {
        let html = render(
            LOGIN_TEMPLATE,
            serde_json::json!({
                "panel": { "name": "Admin", "path": "/admin" },
                "theme": {},
                "error": null,
                "email": null,
                "remember": false,
                "next": null,
            }),
        );

        assert!(html.contains("Sign in"));
        assert!(html.contains("login-card"));
        // The theme bootstrap runs on the login page too.
        assert!(html.contains("loco-admin-theme"), "got: {html}");
        // Branding: the locomotive tile marks the login card.
        assert!(
            html.contains(r#"src="/admin/assets/brand/mark-locomotive-tile.png""#),
            "got: {html}"
        );
        assert!(html.contains(r#"name="email""#));
        assert!(html.contains(r#"name="password""#));
        assert!(html.contains(r#"name="remember""#));
        assert!(html.contains(r#"action="/admin/login""#));
    }

    #[test]
    fn login_template_keeps_input_and_shows_errors() {
        let html = render(
            LOGIN_TEMPLATE,
            serde_json::json!({
                "panel": { "name": "Admin", "path": "/admin" },
                "theme": {},
                "error": "Invalid email or password.",
                "email": "user@example.com",
                "remember": true,
                "next": "/admin/orders",
            }),
        );

        assert!(html.contains(r#"value="user@example.com""#));
        assert!(html.contains("Invalid email or password."));
        assert!(html.contains(r#"aria-invalid="true""#));
        assert!(html.contains("checked"));
        assert!(html.contains("?next=/admin/orders"));
    }

    fn dashboard_data(widgets: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "panel": {
                "name": "Admin",
                "path": "/admin",
                "nav": [
                    { "label": "Dashboard", "href": "/admin", "icon": "layout-dashboard", "icon_svg": "<rect width=\"7\" height=\"9\" x=\"3\" y=\"3\" rx=\"1\"/>", "active": true },
                    { "label": "Posts", "href": "/admin/posts", "icon": "file-text", "icon_svg": "<path d=\"M15 2H6a2 2 0 0 0-2 2v16\"/>", "active": false },
                ],
            },
            "theme": {},
            "principal_pid": "user-1",
            "logout_url": "/admin/logout",
            "assets": { "htmx_url": "/admin/assets/htmx-2.0.4.min.js", "alpine_url": "/admin/assets/alpine-3.14.9.min.js" },
            "widgets": widgets,
        })
    }

    #[test]
    fn dashboard_renders_in_the_sidebar_shell_with_evergreen_default() {
        let html = render(
            DASHBOARD_TEMPLATE,
            dashboard_data(serde_json::json!([{
                "title": "Posts",
                "width": "half",
                "html": "<div class=\"stat-card\"><span class=\"stat-value\">2</span></div>",
            }])),
        );

        assert!(html.contains("app-shell"), "got: {html}");
        assert!(html.contains("sidebar-nav"), "got: {html}");
        // Branding: monogram beside the panel name and the favicon link.
        assert!(
            html.contains(r#"class="brand-mark" src="/admin/assets/brand/mark-monogram-rail.png""#),
            "got: {html}"
        );
        assert!(html.contains(r#"rel="icon""#), "got: {html}");
        // Lucide icon markup is rendered beside the (still visible) label.
        assert!(html.contains("nav-icon"), "got: {html}");
        assert!(
            html.contains(r#"<rect width="7" height="9""#),
            "got: {html}"
        );
        assert!(html.contains(">Dashboard<"), "got: {html}");
        // Motion tokens and the dashboard header effect are in the styles.
        assert!(html.contains("--motion-normal: 160ms"), "got: {html}");
        assert!(html.contains("page-head--dashboard"), "got: {html}");
        // Theme feature: bootstrap script plus the light/dark/system toggle.
        assert!(html.contains("loco-admin-theme"), "got: {html}");
        assert!(html.contains("data-theme-toggle"), "got: {html}");
        assert!(html.contains(r#"data-theme-value="light""#), "got: {html}");
        assert!(html.contains(r#"data-theme-value="dark""#), "got: {html}");
        assert!(html.contains(r#"data-theme-value="system""#), "got: {html}");
        assert!(html.contains(r#":root[data-theme="dark"]"#), "got: {html}");
        // The layout loads the panel-served HTMX script.
        assert!(
            html.contains(r#"src="/admin/assets/htmx-2.0.4.min.js""#),
            "got: {html}"
        );
        // Sign-out control (login enabled) and the delegated data-confirm
        // handler are part of the shell.
        assert!(html.contains(r#"action="/admin/logout""#), "got: {html}");
        assert!(html.contains("Sign out"), "got: {html}");
        assert!(html.contains("[data-confirm]"), "got: {html}");
        // The confirmation dialog and the account menu are part of the shell.
        assert!(html.contains(r#"id="admin-confirm""#), "got: {html}");
        assert!(html.contains(r#"aria-haspopup="menu""#), "got: {html}");
        assert!(html.contains("account-popover"), "got: {html}");
        assert!(html.contains("adminConfirm"), "got: {html}");
        // Global toast region and its client hooks.
        assert!(html.contains(r#"id="toast-region""#), "got: {html}");
        assert!(html.contains(r#"aria-live="polite""#), "got: {html}");
        assert!(html.contains("function adminToast"), "got: {html}");
        assert!(html.contains("htmx:afterSwap"), "got: {html}");
        assert!(html.contains(r#"aria-current="page""#), "got: {html}");
        assert!(html.contains("--accent: #167A5B"), "got: {html}");
        assert!(html.contains("@font-face"), "got: {html}");
        assert!(
            html.contains("/admin/assets/fonts/ibm-plex-sans.woff2"),
            "got: {html}"
        );
        assert!(html.contains("widget-half"), "got: {html}");
        assert!(html.contains("stat-value"), "got: {html}");
        // The inactive destination must not claim to be current.
        assert_eq!(html.matches("aria-current").count(), 1, "got: {html}");
    }

    fn table_data(records: serde_json::Value, query: &str) -> serde_json::Value {
        serde_json::json!({
            "panel": { "name": "Admin", "path": "/admin", "nav": [] },
            "resource": {
                "label": "Posts",
                "slug": "posts",
                "columns": [
                    { "key": "id", "label": "ID", "sortable": false, "kind": "badge" },
                    { "key": "title", "label": "Title", "sortable": true, "kind": "link" },
                ],
                "page": { "records": records, "page": 1, "total_pages": 1, "total": 0 },
            },
            "list": { "search_enabled": true, "query": query, "sort": "title", "dir": "desc" },
            "flash": "Saved.",
            "inline_flash": true,
        })
    }

    #[test]
    fn strip_tags_keeps_text_only() {
        assert_eq!(
            strip_tags("<p>Hello <strong>world</strong></p>"),
            "Hello world"
        );
        assert_eq!(strip_tags("a < b and c > d"), "a d");
        assert_eq!(strip_tags("<script>alert(1)</script>"), "alert(1)");
    }

    #[test]
    fn url_encode_escapes_query_unsafe_characters() {
        assert_eq!(url_encode("hello world&x=1"), "hello%20world%26x%3D1");
        assert_eq!(url_encode("abc-_.~123"), "abc-_.~123");
    }

    #[test]
    fn resource_table_renders_search_sort_and_empty_state() {
        let html = render(
            RESOURCE_TABLE_FRAGMENT,
            table_data(serde_json::json!([]), "hello"),
        );

        assert!(html.contains(r#"id="resource-search""#), "got: {html}");
        assert!(html.contains(r#"value="hello""#), "got: {html}");
        assert!(html.contains(r#"aria-sort="descending""#), "got: {html}");
        assert!(html.contains("sort=title&dir=asc"), "got: {html}");
        assert!(html.contains("q=hello"), "got: {html}");
        assert!(
            html.contains("No records match your search."),
            "got: {html}"
        );
        // Loading wiring: the skeleton overlay is the indicator target
        // for search, sort, refresh, and pagination (M3).
        assert!(
            html.contains(r#"id="resource-table-loading""#),
            "got: {html}"
        );
        assert!(
            html.contains(r##"hx-indicator="#resource-table-loading""##),
            "got: {html}"
        );
        assert!(html.contains("skeleton-row"), "got: {html}");
        // Inline flash renders in swapped fragments...
        assert!(html.contains(r#"class="flash""#), "got: {html}");

        // ...but not on full pages, where the layout shows the toast.
        let mut full_page = table_data(serde_json::json!([]), "hello");
        full_page["inline_flash"] = serde_json::json!(false);
        let html = render(RESOURCE_TABLE_FRAGMENT, full_page);
        assert!(!html.contains(r#"class="flash""#), "got: {html}");
    }

    #[test]
    fn resource_detail_renders_record_and_actions() {
        let html = render(
            RESOURCE_DETAIL_TEMPLATE,
            serde_json::json!({
                "panel": { "name": "Admin", "path": "/admin", "nav": [] },
                "theme": {},
                "principal_pid": "user-1",
                "logout_url": null,
                "resource": { "label": "Posts", "slug": "posts" },
                "record": {
                    "id": "7",
                    "rows": [
                        { "label": "Title", "value": "Hello", "kind": "text" },
                        { "label": "Published", "value": "true", "kind": "boolean" },
                    ],
                },
                "can_edit": true,
                "can_delete": true,
            }),
        );

        assert!(html.contains("Hello"), "got: {html}");
        assert!(html.contains(">Yes<"), "got: {html}");
        assert!(
            html.contains(r#"href="/admin/posts/7/edit""#),
            "got: {html}"
        );
        assert!(
            html.contains("data-confirm=\"Delete record 7?"),
            "got: {html}"
        );
        assert!(html.contains("Back to posts"), "got: {html}");
    }

    #[test]
    fn resource_form_renders_select_date_hint_and_aria_errors() {
        // Declared separately: nesting the repeater literal inline exceeds
        // serde_json's macro recursion limit.
        let repeater = serde_json::json!({
            "name": "lines", "label": "Lines", "kind": "repeater", "required": false,
            "value": null, "checked": false, "error": null, "hint": null, "span": "full", "values": [],
            "accept": [], "max_size": 0, "options": [], "max_items": 3,
            "subfields": [{ "name": "label", "label": "Label", "kind": "text", "required": true, "options": [] }],
            "rows": [{ "key": "u1", "cells": [{ "name": "label", "label": "Label", "kind": "text", "required": true, "options": [], "value": "Apples", "checked": false, "error": null, "input_id": "f-lines-u1-label" }] }],
        });
        let rich_text = serde_json::json!({
            "name": "content", "label": "Content", "kind": "rich_text", "required": true,
            "value": "<p>Hello</p>", "checked": false, "error": null, "hint": null, "span": "full",
            "values": [], "accept": [], "max_size": 0, "options": [], "max_items": 0,
            "toolbar": [
                { "command": "bold", "glyph": "B", "label": "Bold" },
                { "command": "link", "glyph": "↗", "label": "Link" }
            ],
            "preset": "default",
        });
        let html = render(
            RESOURCE_FORM_TEMPLATE,
            serde_json::json!({
                "panel": { "name": "Admin", "path": "/admin", "nav": [] },
                "theme": {},
                "principal_pid": "user-1",
                "logout_url": null,
                "form": {
                    "title": "New Orders",
                    "action": "/admin/orders",
                    "cancel_url": "/admin/orders",
                    "multipart": true,
                    "uploads_base": "/admin/orders/uploads",
                    "errors": [{ "field": "total", "message": "Total is required" }],
                    "sections": [
                        {
                            "title": "Order details",
                            "description": "Amounts and lifecycle.",
                            "fields": [
                                { "name": "status", "label": "Status", "kind": "select", "required": true,
                                  "value": "paid", "checked": false, "error": null, "hint": "Lifecycle of the order.", "span": "half",
                                  "options": [{ "value": "new", "label": "New" }, { "value": "paid", "label": "Paid" }] },
                                { "name": "total", "label": "Total", "kind": "number", "required": true,
                                  "value": "", "checked": false, "error": "Total is required", "hint": null, "span": "half", "options": [] },
                            ],
                        },
                        {
                            "title": null,
                            "description": null,
                            "fields": [
                                { "name": "due", "label": "Due date", "kind": "date", "required": false,
                                  "value": "2026-12-24", "checked": false, "error": null, "hint": null, "span": "full", "options": [] },
                                { "name": "visibility", "label": "Visibility", "kind": "radio", "required": true,
                                  "value": "public", "checked": false, "error": null, "hint": null, "span": "full",
                                  "options": [{ "value": "public", "label": "Public" }, { "value": "private", "label": "Private" }] },
                                { "name": "meta", "label": "Metadata", "kind": "json", "required": false,
                                  "value": "{\"a\":1}", "checked": false, "error": null, "hint": null, "span": "full", "options": [] },
                                { "name": "labels", "label": "Labels", "kind": "multi_select", "required": false,
                                  "value": null, "checked": false, "error": null, "hint": null, "span": "full", "values": ["featured"],
                                  "options": [{ "value": "featured", "label": "Featured" }, { "value": "urgent", "label": "Urgent" }] },
                                { "name": "receipt", "label": "Receipt", "kind": "file", "required": false,
                                  "value": "abc-123.png", "checked": false, "error": null, "hint": "PNG only.", "span": "full", "values": [],
                                  "accept": ["image/png"], "max_size": 5242880, "options": [] },
                                repeater,
                                rich_text,
                            ],
                        },
                    ],
                },
                "relations": [],
                "related": [],
            }),
        );

        // Sections render as fieldsets with their heading and description.
        assert!(
            html.contains("<fieldset class=\"form-section\">"),
            "got: {html}"
        );
        assert!(
            html.contains("<legend>Order details</legend>"),
            "got: {html}"
        );
        assert!(html.contains("Amounts and lifecycle."), "got: {html}");
        // Half-width fields opt into the second grid column.
        assert!(html.contains("form-field span-half"), "got: {html}");
        assert!(html.contains("form-field span-full"), "got: {html}");
        // Radio groups are a fieldset with a legend and one control per
        // option, the selected one checked.
        assert!(
            html.contains(r#"<fieldset class="choice-group""#),
            "got: {html}"
        );
        assert!(html.contains("<legend>Visibility"), "got: {html}");
        assert!(html.contains(r#"value="public" checked"#), "got: {html}");
        // Multi-select echo-back renders a checkbox list with the saved
        // values checked and the others unchecked.
        assert!(
            html.contains(r#"name="labels" value="featured" checked"#),
            "got: {html}"
        );
        assert!(
            html.contains(r#"name="labels" value="urgent">"#),
            "got: {html}"
        );
        // JSON fields render as a monospace textarea.
        assert!(
            html.contains("<textarea id=\"f-meta\" name=\"meta\" class=\"mono\"")
                || html.contains("class=\"mono\" spellcheck=\"false\""),
            "got: {html}"
        );
        // File fields: multipart encoding, declared accept list, the current
        // file link, and an explicit clear checkbox.
        assert!(
            html.contains(r#"enctype="multipart/form-data""#),
            "got: {html}"
        );
        assert!(
            html.contains(r#"type="file" id="f-receipt" name="receipt" accept="image/png""#),
            "got: {html}"
        );
        assert!(
            html.contains(r#"href="/admin/orders/uploads/abc-123.png""#),
            "got: {html}"
        );
        assert!(html.contains(r#"name="receipt__clear""#), "got: {html}");
        // Repeaters: Alpine state, keyed row names, and the row template.
        assert!(html.contains(r#"x-data="repeater(3)""#), "got: {html}");
        assert!(html.contains(r#"name="lines[u1][label]""#), "got: {html}");
        assert!(html.contains(r#"id="f-lines-u1-label""#), "got: {html}");
        assert!(html.contains(r#"x-ref="rowTemplate""#), "got: {html}");
        assert!(html.contains("__KEY__"), "got: {html}");
        // Rich text: adapter hooks, toolbar from the declared tools, and a
        // named textarea fallback with the escaped current content.
        assert!(html.contains("data-rich-text"), "got: {html}");
        assert!(html.contains(r#"data-command="bold""#), "got: {html}");
        assert!(html.contains(r#"aria-label="Bold""#), "got: {html}");
        assert!(
            html.contains(r#"name="content" data-editor-input"#),
            "got: {html}"
        );
        assert!(html.contains("&lt;p&gt;Hello&lt;/p&gt;"), "got: {html}");
        assert!(html.contains("<select"), "got: {html}");
        assert!(
            html.contains(r#"<option value="paid" selected>Paid</option>"#),
            "got: {html}"
        );
        assert!(html.contains(r#"type="date""#), "got: {html}");
        assert!(html.contains(r#"value="2026-12-24""#), "got: {html}");
        // Hint and error are programmatically associated with their controls.
        assert!(html.contains(r#"id="f-status-hint""#), "got: {html}");
        assert!(
            html.contains(r#"aria-describedby="f-status-hint""#),
            "got: {html}"
        );
        assert!(html.contains(r#"aria-invalid="true""#), "got: {html}");
        assert!(
            html.contains(r#"aria-describedby="f-total-error""#),
            "got: {html}"
        );
        assert!(html.contains(r#"id="f-total-error""#), "got: {html}");
        // The error summary links to the invalid field.
        assert!(html.contains(r##"href="#f-total""##), "got: {html}");
    }

    #[test]
    fn error_page_renders_status_and_escapes_the_message() {
        let html = error_page_html(
            "Admin",
            "/admin",
            &std::collections::HashMap::new(),
            404,
            "nothing <script>alert(1)</script> here",
        );

        assert!(html.contains("404"), "got: {html}");
        assert!(html.contains("Not found"), "got: {html}");
        assert!(html.contains(r#"href="/admin""#), "got: {html}");
        assert!(!html.contains("<script>alert(1)</script>"), "got: {html}");
        assert!(html.contains("&lt;script&gt;"), "got: {html}");
    }

    #[test]
    fn related_list_search_keeps_a_stable_id_for_focus_restoration() {
        // The search input sits inside the HTMX swap target; HTMX restores
        // focus (and caret) after a swap only when the input keeps a stable
        // id, so the id must always be rendered.
        let html = render(
            RELATED_LIST_FRAGMENT,
            serde_json::json!({
                "name": "orders",
                "label": "Orders",
                "columns": [{ "key": "id", "label": "ID" }],
                "record_path": "/admin/orders",
                "detach": false,
                "relation_base": "/admin/customers/1/relation/orders",
                "page": { "records": [], "page": 1, "total_pages": 1, "total": 0 },
                "query": "",
                "list_url": "/admin/customers/1/relation/orders/list",
            }),
        );

        assert!(
            html.contains(r#"id="related-orders-search""#),
            "got: {html}"
        );
        assert!(html.contains("No orders yet."), "got: {html}");
        // Loading wiring for pagination/search swaps of this list (M3).
        assert!(
            html.contains(r#"id="related-orders-loading""#),
            "got: {html}"
        );
        assert!(
            html.contains(r##"hx-indicator="#related-orders-loading""##),
            "got: {html}"
        );
    }

    #[test]
    fn vendored_htmx_asset_is_the_pinned_build() {
        assert!(HTMX_JS.contains("htmx"), "asset must be the HTMX library");
        assert!(
            HTMX_ASSET_PATH.contains("2.0.4"),
            "asset URL must stay versioned for immutable caching"
        );
        assert!(HTMX_JS.len() > 10_000, "asset must not be truncated");
        assert_eq!(&FONT_WOFF2[..4], b"wOF2", "font asset must be a woff2 file");
        assert!(FONT_WOFF2.len() > 10_000, "font must not be truncated");
    }

    #[test]
    fn dashboard_without_widgets_shows_an_empty_state() {
        let html = render(DASHBOARD_TEMPLATE, dashboard_data(serde_json::json!([])));

        assert!(html.contains("empty-state"), "got: {html}");
        assert!(html.contains("No widgets yet"), "got: {html}");
    }

    #[test]
    fn has_one_card_renders_empty_state_and_record() {
        let empty = render(
            RELATED_ONE_CARD_FRAGMENT,
            serde_json::json!({
                "name": "profile",
                "label": "Profile",
                "record_id": null,
                "rows": [],
                "record_path": null,
                "card_url": "/admin/users/1/relation/profile/card",
                "form_url": "/admin/users/1/relation/profile/form",
            }),
        );
        assert!(empty.contains("No profile yet."));
        assert!(empty.contains("Create Profile"));
        assert!(!empty.contains(">Edit<"));

        let filled = render(
            RELATED_ONE_CARD_FRAGMENT,
            serde_json::json!({
                "name": "profile",
                "label": "Profile",
                "record_id": "7",
                "rows": [{ "label": "Bio", "value": "Hello", "kind": "text" }],
                "record_path": "/admin/profiles",
                "card_url": "/admin/users/1/relation/profile/card",
                "form_url": "/admin/users/1/relation/profile/form",
            }),
        );
        assert!(filled.contains("Hello"));
        assert!(filled.contains("Bio"));
        assert!(filled.contains(">Edit<"));
        assert!(filled.contains("/admin/profiles/7"));
    }

    #[test]
    fn has_one_form_renders_fields_and_errors() {
        let html = render(
            RELATED_ONE_FORM_FRAGMENT,
            serde_json::json!({
                "name": "profile",
                "title": "New Profile",
                "errors": [{ "field": "bio", "message": "Bio is required" }],
                "fields": [{
                    "name": "bio",
                    "label": "Bio",
                    "kind": "textarea",
                    "required": true,
                    "value": null,
                    "checked": false,
                    "error": "Bio is required",
                }],
                "card_url": "/admin/users/1/relation/profile/card",
                "save_url": "/admin/users/1/relation/profile/save",
            }),
        );
        assert!(html.contains("New Profile"));
        assert!(html.contains(r#"hx-post="/admin/users/1/relation/profile/save""#));
        assert!(html.contains("Bio is required"));
        assert!(html.contains("<textarea"));
        assert!(html.contains("required"));
    }
}
