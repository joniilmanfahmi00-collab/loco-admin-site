//! Server-side HTML sanitization for rich text fields.
//!
//! The editor (frontend) only controls the writing experience; this module is
//! the content contract (`docs/16-rich-editor-architecture.md` §6, §8, §9):
//! an explicit allowlist sanitizes every submitted HTML string before it can
//! reach the database, and [`SanitizedHtml`] marks the result as safe.

use std::collections::{HashMap, HashSet};

use ammonia::Builder;

/// Hard cap for one rich text value, in bytes, applied before sanitization
/// (RT-SEC-005).
pub const MAX_RICH_TEXT_BYTES: usize = 200 * 1024;

/// Sanitizer presets (explicit allowlists, `docs/16` §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RichTextPreset {
    /// Paragraphs, basic emphasis, line breaks and links.
    Plain,
    /// General administration content: headings, lists, blockquote, rule.
    #[default]
    Default,
    /// Editorial content: everything in [`RichTextPreset::Default`] plus
    /// preformatted and inline code.
    Article,
}

impl RichTextPreset {
    /// Stable preset name shared with templates.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Default => "default",
            Self::Article => "article",
        }
    }

    /// Allowed elements of this preset.
    fn tags(self) -> HashSet<&'static str> {
        let base = ["p", "br", "strong", "b", "em", "i", "u", "s", "del", "a"];
        let mut tags: HashSet<&str> = base.into_iter().collect();
        if self != Self::Plain {
            tags.extend(["h1", "h2", "h3", "ul", "ol", "li", "blockquote", "hr"]);
        }
        if self == Self::Article {
            tags.extend(["pre", "code"]);
        }
        tags
    }
}

/// HTML that passed the sanitizer. Constructing it is only possible through
/// [`sanitize`], so templates can render it as raw HTML deliberately.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanitizedHtml(String);

impl SanitizedHtml {
    /// The sanitized markup.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consume it into the sanitized markup.
    #[must_use]
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl std::fmt::Display for SanitizedHtml {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Sanitize `html` with `preset`.
///
/// Rejects oversized input before parsing; everything else is filtered by the
/// allowlist (unknown elements are dropped, dangerous URL schemes removed,
/// comments stripped, event-handler attributes never allowed).
pub fn sanitize(html: &str, preset: RichTextPreset) -> Result<SanitizedHtml, String> {
    if html.len() > MAX_RICH_TEXT_BYTES {
        return Err(format!(
            "content exceeds the {} KiB limit",
            MAX_RICH_TEXT_BYTES / 1024
        ));
    }

    let attributes: HashMap<&str, HashSet<&str>> =
        [("a", ["href", "title"].into_iter().collect::<HashSet<_>>())]
            .into_iter()
            .collect();
    let schemes: HashSet<&str> = ["http", "https", "mailto"].into_iter().collect();

    let cleaned = Builder::default()
        .tags(preset.tags())
        .tag_attributes(attributes)
        .generic_attributes(HashSet::new())
        .url_schemes(schemes)
        .link_rel(Some("noopener noreferrer"))
        .strip_comments(true)
        .clean_content_tags(["script", "style"].into_iter().collect())
        .clean(html)
        .to_string();
    Ok(SanitizedHtml(cleaned))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_clean(html: &str) -> String {
        sanitize(html, RichTextPreset::Default)
            .expect("sanitization must succeed")
            .into_inner()
    }

    #[test]
    fn allowed_markup_survives() {
        let html = "<h2>Title</h2><p><strong>Bold</strong> and <em>italic</em></p><ul><li>one</li></ul><blockquote>q</blockquote><hr>";
        let cleaned = default_clean(html);
        for tag in [
            "<h2>",
            "<strong>",
            "<em>",
            "<ul>",
            "<li>",
            "<blockquote>",
            "<hr>",
        ] {
            assert!(cleaned.contains(tag), "missing {tag} in: {cleaned}");
        }
    }

    #[test]
    fn xss_payloads_never_survive() {
        let payloads = [
            "<script>alert(1)</script>",
            "<img src=x onerror=alert(1)>",
            "<a href=\"javascript:alert(1)\">click</a>",
            "<div onclick=\"alert(1)\">x</div>",
            "<iframe src=\"https://example.com\"></iframe>",
            "<svg onload=alert(1)></svg>",
            "<a href=\"data:text/html;base64,PHNjcmlwdD4=\">x</a>",
            "<p style=\"background:url(javascript:alert(1))\">x</p>",
            "<scr<script>ipt>alert(1)</scr</script>ipt>",
        ];
        for payload in payloads {
            let cleaned = default_clean(payload);
            let lowered = cleaned.to_lowercase();
            for dangerous in [
                "<script",
                "onerror",
                "onclick",
                "onload",
                "javascript:",
                "<iframe",
                "<svg",
                "data:text",
            ] {
                assert!(
                    !lowered.contains(dangerous),
                    "`{dangerous}` survived `{payload}` as `{cleaned}`"
                );
            }
        }
    }

    #[test]
    fn links_keep_safe_schemes_only() {
        let cleaned = default_clean(
            "<a href=\"https://example.com\">https</a><a href=\"mailto:a@b.c\">mail</a><a href=\"ftp://x\">ftp</a>",
        );
        assert!(cleaned.contains("https://example.com"), "got: {cleaned}");
        assert!(cleaned.contains("mailto:a@b.c"), "got: {cleaned}");
        assert!(!cleaned.contains("ftp://"), "got: {cleaned}");
        assert!(cleaned.contains("noopener"), "got: {cleaned}");
    }

    #[test]
    fn presets_are_explicit_allowlists() {
        let plain = sanitize("<h2>H</h2><p>x</p><pre>p</pre>", RichTextPreset::Plain)
            .expect("ok")
            .into_inner();
        assert!(!plain.contains("<h2>"), "got: {plain}");
        assert!(!plain.contains("<pre>"), "got: {plain}");
        assert!(plain.contains("<p>x</p>"), "got: {plain}");

        let article = sanitize("<pre><code>x</code></pre>", RichTextPreset::Article)
            .expect("ok")
            .into_inner();
        assert!(article.contains("<code>"), "got: {article}");
    }

    #[test]
    fn oversized_input_is_rejected_before_parsing() {
        let huge = "x".repeat(MAX_RICH_TEXT_BYTES + 1);
        assert!(sanitize(&huge, RichTextPreset::Default).is_err());
    }

    #[test]
    fn malformed_html_is_handled_safely() {
        let cleaned = default_clean("<p>open <strong>bold <a href=\"https://x\">link");
        let lowered = cleaned.to_lowercase();
        assert!(!lowered.contains("<script"), "got: {cleaned}");
    }
}
