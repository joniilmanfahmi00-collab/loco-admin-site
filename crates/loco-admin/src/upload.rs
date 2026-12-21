//! Multipart form extraction and uploaded-file validation.
//!
//! Handlers accept [`AdminForm`], which parses both urlencoded and multipart
//! bodies into one [`FormInput`]: text parts become (name, value) pairs and
//! file parts become [`UploadedFile`]s. File parts are validated against the
//! declared field allowlist before anything is stored
//! (`docs/05-form-builder.md` §5.6, `docs/11-security.md`).

use axum::body::Bytes;
use axum::extract::{FromRequest, Multipart, Request};
use axum::http::header;
use axum::response::{IntoResponse, Response};

use crate::error::AdminError;
use crate::resource::{FormInput, MAX_UPLOAD_FILES};

/// Hard cap for one uploaded file; declared per-field limits are lower.
pub const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;
/// Hard cap for all uploaded files in one request.
pub const MAX_TOTAL_UPLOAD_BYTES: usize = 20 * 1024 * 1024;

/// A file part received in a multipart form.
///
/// `file_name` is client-supplied metadata only: it is never used to build a
/// storage path.
#[derive(Debug, Clone)]
pub struct UploadedFile {
    /// Name of the form field this file was submitted under.
    pub field: String,
    /// Original file name as sent by the client (display only).
    pub file_name: String,
    /// Content type as sent by the client (never trusted; signatures are).
    pub content_type: Option<String>,
    /// File bytes.
    pub bytes: Bytes,
}

/// File types the panel can validate by their magic bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadType {
    /// PNG image.
    Png,
    /// JPEG image.
    Jpeg,
    /// WebP image.
    Webp,
    /// PDF document.
    Pdf,
}

impl UploadType {
    /// Common image types (inline-servable after signature validation).
    pub const IMAGES: [UploadType; 3] = [UploadType::Png, UploadType::Jpeg, UploadType::Webp];

    /// MIME type of this file type.
    #[must_use]
    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Pdf => "application/pdf",
        }
    }

    /// Canonical file extension (without the dot).
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
            Self::Pdf => "pdf",
        }
    }

    /// Whether this type may be served inline (images only; PDFs and
    /// everything else download as attachments).
    #[must_use]
    pub fn is_inline_safe(self) -> bool {
        matches!(self, Self::Png | Self::Jpeg | Self::Webp)
    }

    /// The type for a stored file extension.
    #[must_use]
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "webp" => Some(Self::Webp),
            "pdf" => Some(Self::Pdf),
            _ => None,
        }
    }

    /// Detect the type from the content's magic bytes.
    #[must_use]
    pub fn detect(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
            Some(Self::Png)
        } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
            Some(Self::Webp)
        } else if bytes.starts_with(b"%PDF-") {
            Some(Self::Pdf)
        } else {
            None
        }
    }
}

/// Form extractor accepting both urlencoded and multipart bodies.
///
/// Must be the last handler argument (it consumes the request body).
pub struct AdminForm {
    /// Parsed form data (pairs plus uploaded files).
    pub input: FormInput,
}

fn invalid(message: impl Into<String>) -> Response {
    AdminError::Validation(message.into()).into_response()
}

impl<S> FromRequest<S> for AdminForm
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let content_type = req
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_string();

        if !content_type.starts_with("multipart/form-data") {
            let axum::Form(pairs) = axum::Form::<Vec<(String, String)>>::from_request(req, state)
                .await
                .map_err(|_| invalid("invalid form submission"))?;
            return Ok(Self {
                input: FormInput::from_pairs(pairs),
            });
        }

        let mut multipart = Multipart::from_request(req, state)
            .await
            .map_err(|_| invalid("invalid multipart submission"))?;
        let mut pairs = Vec::new();
        let mut files = Vec::new();
        let mut total = 0usize;

        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|_| invalid("malformed multipart body"))?
        {
            let name = field.name().unwrap_or_default().to_string();
            if let Some(file_name) = field.file_name() {
                let file_name = file_name.to_string();
                let content_type = field.content_type().map(ToString::to_string);
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|_| invalid("could not read uploaded file"))?;
                // A file input left empty is still sent as a part with an
                // empty name and no bytes: treat it as "no file".
                if file_name.is_empty() && bytes.is_empty() {
                    continue;
                }
                if bytes.len() > MAX_UPLOAD_BYTES {
                    return Err(invalid(format!(
                        "`{name}`: file exceeds the {} MiB request limit",
                        MAX_UPLOAD_BYTES / 1024 / 1024
                    )));
                }
                total += bytes.len();
                if total > MAX_TOTAL_UPLOAD_BYTES {
                    return Err(invalid(format!(
                        "uploads exceed the {} MiB request limit",
                        MAX_TOTAL_UPLOAD_BYTES / 1024 / 1024
                    )));
                }
                if files.len() >= MAX_UPLOAD_FILES {
                    return Err(invalid(format!(
                        "at most {MAX_UPLOAD_FILES} files can be uploaded at once"
                    )));
                }
                files.push(UploadedFile {
                    field: name,
                    file_name,
                    content_type,
                    bytes,
                });
            } else {
                let text = field
                    .text()
                    .await
                    .map_err(|_| invalid("could not read submitted field"))?;
                pairs.push((name, text));
            }
        }

        Ok(Self {
            input: FormInput::from_parts(pairs, files),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_are_detected_from_magic_bytes() {
        assert_eq!(
            UploadType::detect(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0]),
            Some(UploadType::Png)
        );
        assert_eq!(
            UploadType::detect(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some(UploadType::Jpeg)
        );
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&[0, 0, 0, 0]);
        webp.extend_from_slice(b"WEBP");
        assert_eq!(UploadType::detect(&webp), Some(UploadType::Webp));
        assert_eq!(UploadType::detect(b"%PDF-1.7"), Some(UploadType::Pdf));
        // HTML disguised as an image is not a known signature.
        assert_eq!(UploadType::detect(b"<html><script>"), None);
        assert_eq!(UploadType::detect(b"<svg xmlns="), None);
    }

    #[test]
    fn extensions_round_trip_and_images_are_inline_safe() {
        for kind in [
            UploadType::Png,
            UploadType::Jpeg,
            UploadType::Webp,
            UploadType::Pdf,
        ] {
            assert_eq!(UploadType::from_extension(kind.extension()), Some(kind));
        }
        assert_eq!(UploadType::from_extension("exe"), None);
        assert!(UploadType::Png.is_inline_safe());
        assert!(!UploadType::Pdf.is_inline_safe());
    }
}
