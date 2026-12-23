//! Resource abstractions: explicit columns/fields and the type-erased CRUD
//! contract a panel routes to.
//!
//! Following `docs/04-resource-system.md`, a resource must declare every
//! exposed column and field - nothing is inferred from the database schema.

pub mod form;
pub mod relation;
pub mod sea_orm_resource;
pub mod table;

pub use form::{
    FieldKind, FieldSpan, Form, FormField, FormSection, FormSectionMeta, RepeaterField,
};
pub use relation::{
    BelongsTo, BelongsToMany, BelongsToManyConfigView, BelongsToManyOps, HasMany,
    HasManyConfigView, HasManyOps, HasOne, HasOneConfigView, HasOneOps, OptionView,
    RelationConfigView,
};
pub use sea_orm_resource::{SeaOrmResource, DEFAULT_PER_PAGE, MAX_PER_PAGE};
pub use table::{Table, TableColumn};

use std::collections::HashMap;

use async_trait::async_trait;
use loco_rs::auth::jwt::UserClaims;
use loco_rs::prelude::*;
use serde::Serialize;

use crate::error::AdminResult;

/// Operations a panel may perform on a resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// List records.
    List,
    /// Read one record (e.g. the edit form).
    View,
    /// Show the create form and create records.
    Create,
    /// Update records.
    Update,
    /// Delete records.
    Delete,
}

/// Authorization hook, enforced server-side for every operation.
///
/// Authentication itself is the host app's job (JWT extractor); a policy
/// narrows what an authenticated principal may do.
pub trait Policy: Send + Sync {
    /// Whether `principal` may perform `action`.
    fn can(&self, principal: &UserClaims, action: Action) -> bool;
}

/// Policy allowing every action to any authenticated principal.
pub struct AllowAuthenticated;

impl Policy for AllowAuthenticated {
    fn can(&self, _principal: &UserClaims, _action: Action) -> bool {
        true
    }
}

/// A table column as rendered: stable key plus label.
#[derive(Debug, Clone, Serialize)]
pub struct ColumnView {
    /// Column key (database column name).
    pub key: String,
    /// Human-readable label.
    pub label: String,
    /// Whether the list may be sorted by this column.
    pub sortable: bool,
    /// How cells of this column are presented.
    pub kind: CellKind,
}

/// Query controls of one resource list request.
///
/// `sort` carries a browser-supplied column key: implementations must
/// only honor keys they explicitly allowlisted (see
/// `TableColumn::sortable`); unknown keys must be ignored, never turned
/// into SQL.
#[derive(Debug, Clone, Default)]
pub struct ListQuery {
    /// 1-based page number.
    pub page: u64,
    /// Page size (implementations clamp it).
    pub per_page: u64,
    /// Free-text search (matched against declared search columns only).
    pub search: String,
    /// Column key to sort by, when allowlisted by the resource.
    pub sort: Option<String>,
    /// Sort descending instead of ascending.
    pub descending: bool,
}

/// How a table cell is presented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CellKind {
    /// Plain text.
    Text,
    /// Inline badge.
    Badge,
    /// Boolean rendered as a check/cross.
    Boolean,
    /// Numeric value, right-aligned.
    Number,
    /// Timestamp value, formatted for display.
    DateTime,
    /// Value rendered as a link to the record's detail page.
    Link,
    /// Sanitized HTML: escaped in tables, rendered on the detail page.
    RichText,
}

/// One rendered table cell.
#[derive(Debug, Clone, Serialize)]
pub struct Cell {
    /// Display value.
    pub value: String,
    /// Presentation kind.
    pub kind: CellKind,
}

/// A form field as rendered.
#[derive(Debug, Clone, Serialize)]
pub struct FieldView {
    /// Field name (database column name), the submitted form key.
    pub name: String,
    /// Human-readable label.
    pub label: String,
    /// Input kind.
    pub kind: FieldKind,
    /// Whether a value is mandatory.
    pub required: bool,
    /// Current value, if any.
    pub value: Option<String>,
    /// Checkbox state.
    pub checked: bool,
    /// Per-field validation error, if any.
    pub error: Option<String>,
    /// Help text shown under the control, if declared.
    pub hint: Option<String>,
    /// Width inside the form grid.
    pub span: crate::resource::form::FieldSpan,
    /// Choices for select fields as (value, label) pairs.
    pub options: Vec<SelectOption>,
    /// Selected values of a multi-value field (echo-back).
    pub values: Vec<String>,
    /// Accepted MIME types of a file field.
    pub accept: Vec<String>,
    /// Maximum size of a file field in bytes.
    pub max_size: u64,
    /// Subfields of a repeater field (used by the row template).
    pub subfields: Vec<RepeaterSubfieldView>,
    /// Rendered rows of a repeater field.
    pub rows: Vec<RepeaterRowView>,
    /// Maximum number of repeater items.
    pub max_items: usize,
    /// Enabled toolbar controls of a rich text field.
    pub toolbar: Vec<RichTextToolView>,
    /// Sanitizer preset name of a rich text field.
    pub preset: String,
}

/// One rich text toolbar control as rendered.
#[derive(Debug, Clone, Serialize)]
pub struct RichTextToolView {
    /// Command name shared with the editor adapter.
    pub command: String,
    /// Visible short glyph (always paired with the label).
    pub glyph: String,
    /// Accessible label.
    pub label: String,
}

/// One repeater subfield as rendered.
#[derive(Debug, Clone, Serialize)]
pub struct RepeaterSubfieldView {
    /// Submitted key inside each item.
    pub name: String,
    /// Human-readable label.
    pub label: String,
    /// Input kind.
    pub kind: FieldKind,
    /// Whether a value is mandatory per item.
    pub required: bool,
    /// Choices for select subfields.
    pub options: Vec<SelectOption>,
}

/// One cell of a repeater row.
#[derive(Debug, Clone, Serialize)]
pub struct RepeaterCellView {
    /// Subfield key.
    pub name: String,
    /// Human-readable label.
    pub label: String,
    /// Input kind.
    pub kind: FieldKind,
    /// Whether a value is mandatory per item.
    pub required: bool,
    /// Choices for select subfields.
    pub options: Vec<SelectOption>,
    /// Current value.
    pub value: String,
    /// Checkbox state.
    pub checked: bool,
    /// Per-cell validation error.
    pub error: Option<String>,
    /// Stable element id (`{field}-{row key}-{subfield}`).
    pub input_id: String,
}

/// One rendered repeater row.
#[derive(Debug, Clone, Serialize)]
pub struct RepeaterRowView {
    /// Stable row key (submitted key or `stored-{index}`).
    pub key: String,
    /// Cells in subfield order.
    pub cells: Vec<RepeaterCellView>,
}

/// One choice of a select field as rendered.
#[derive(Debug, Clone, Serialize)]
pub struct SelectOption {
    /// Submitted value.
    pub value: String,
    /// Display label.
    pub label: String,
}

/// A validation error attached to a form field.
#[derive(Debug, Clone, Serialize)]
pub struct FieldError {
    /// Field name the error belongs to.
    pub field: String,
    /// Human-readable message.
    pub message: String,
}

/// One record rendered for the table, plus the values needed by the edit
/// form (`form_values`, never serialized into list responses).
#[derive(Debug, Clone, Serialize)]
pub struct RecordView {
    /// Primary-key value rendered as a string (used in URLs).
    pub id: String,
    /// One cell per table column, in declaration order.
    pub cells: Vec<Cell>,
    /// Field name -> display value for form pre-filling.
    #[serde(skip_serializing)]
    pub form_values: HashMap<String, String>,
    /// Field name -> selected values for multi-value fields.
    #[serde(skip_serializing)]
    pub form_multi_values: HashMap<String, Vec<String>>,
}

impl RecordView {
    /// Echo-back values for rendering a form from this record.
    pub fn to_form_values(&self) -> FormValues {
        FormValues {
            single: self.form_values.clone(),
            multi: self.form_multi_values.clone(),
            ordered: Vec::new(),
        }
    }
}

/// One bounded page of records.
#[derive(Debug, Clone, Serialize)]
pub struct RecordPage {
    /// Records on this page.
    pub records: Vec<RecordView>,
    /// 1-based page number.
    pub page: u64,
    /// Total number of pages.
    pub total_pages: u64,
    /// Total number of records.
    pub total: u64,
}

/// Maximum values one multi-value field accepts per submission.
pub const MAX_MULTI_VALUES: usize = 50;

/// Maximum file parts accepted in one submission.
pub const MAX_UPLOAD_FILES: usize = 10;

/// Raw submitted form data: ordered (name, value) pairs plus uploaded files.
///
/// Repeated keys survive extraction (a browser sends one pair per selected
/// option of a multi-value control); `get` keeps the historic single-value
/// behavior while `get_all` exposes every value in submission order.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FormInput {
    pairs: Vec<(String, String)>,
    #[serde(skip)]
    files: Vec<crate::upload::UploadedFile>,
}

impl FormInput {
    /// Wrap extracted (name, value) pairs.
    #[must_use]
    pub fn from_pairs(pairs: Vec<(String, String)>) -> Self {
        Self {
            pairs,
            files: Vec::new(),
        }
    }

    /// Wrap extracted text pairs and uploaded files.
    #[must_use]
    pub fn from_parts(
        pairs: Vec<(String, String)>,
        files: Vec<crate::upload::UploadedFile>,
    ) -> Self {
        Self { pairs, files }
    }

    /// Uploaded file parts, in submission order.
    #[must_use]
    pub fn files(&self) -> &[crate::upload::UploadedFile] {
        &self.files
    }

    /// Append one (name, value) pair (used when a validated upload becomes
    /// the field's stored value).
    pub fn push(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.pairs.push((name.into(), value.into()));
    }

    /// Drop every submitted value for `name` (single or repeated).
    pub fn remove(&mut self, name: &str) {
        self.pairs.retain(|(key, _)| key != name);
    }

    /// Last submitted value for `name` (as with the former map).
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        self.pairs
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Every submitted value for `name`, in submission order.
    #[must_use]
    pub fn get_all(&self, name: &str) -> Vec<&str> {
        self.pairs
            .iter()
            .filter(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
            .collect()
    }

    /// Whether `name` was submitted at least once.
    #[must_use]
    pub fn contains_key(&self, name: &str) -> bool {
        self.pairs.iter().any(|(key, _)| key == name)
    }

    /// Names submitted more than once, in first-occurrence order.
    #[must_use]
    pub fn repeated_keys(&self) -> Vec<&str> {
        let mut seen: Vec<&str> = Vec::new();
        let mut repeated: Vec<&str> = Vec::new();
        for (key, _) in &self.pairs {
            if seen.contains(&key.as_str()) {
                if !repeated.contains(&key.as_str()) {
                    repeated.push(key);
                }
            } else {
                seen.push(key);
            }
        }
        repeated
    }

    /// Echo-back values for rendering a form from a submission.
    #[must_use]
    pub fn to_form_values(&self) -> FormValues {
        let mut single = HashMap::new();
        let mut multi: HashMap<String, Vec<String>> = HashMap::new();
        for (key, value) in &self.pairs {
            single.insert(key.clone(), value.clone());
            multi.entry(key.clone()).or_default().push(value.clone());
        }
        FormValues {
            single,
            multi,
            ordered: self.pairs.clone(),
        }
    }

    /// Items of a repeater field submitted as `{field}[{key}][{subfield}]`,
    /// grouped by key in submission order.
    #[must_use]
    pub fn repeater_rows(&self, field: &str) -> Vec<(String, Vec<(String, String)>)> {
        let prefix = format!("{field}[");
        let mut rows: Vec<(String, Vec<(String, String)>)> = Vec::new();
        for (name, value) in &self.pairs {
            let Some(rest) = name.strip_prefix(&prefix) else {
                continue;
            };
            let Some((key, subfield)) = rest.split_once("][") else {
                continue;
            };
            let Some(subfield) = subfield.strip_suffix(']') else {
                continue;
            };
            if key.is_empty() || subfield.is_empty() {
                continue;
            }
            match rows.iter_mut().find(|(existing, _)| existing == key) {
                Some((_, pairs)) => pairs.push((subfield.to_string(), value.clone())),
                None => rows.push((key.to_string(), vec![(subfield.to_string(), value.clone())])),
            }
        }
        rows
    }
}

impl From<HashMap<String, String>> for FormInput {
    fn from(map: HashMap<String, String>) -> Self {
        Self {
            pairs: map.into_iter().collect(),
            files: Vec::new(),
        }
    }
}

/// Values echoed back into a form: one value per single field plus the
/// selected values per multi-value field.
#[derive(Debug, Clone, Default)]
pub struct FormValues {
    /// Single values (foreign keys included).
    pub single: HashMap<String, String>,
    /// Selected values per multi-value field.
    pub multi: HashMap<String, Vec<String>>,
    /// Submitted pairs in order (empty for record pre-fills).
    pub ordered: Vec<(String, String)>,
}

/// Outcome of a create/update operation.
#[derive(Debug)]
pub enum FormOutcome {
    /// Record inserted; carries its primary-key string.
    Created(String),
    /// Record saved.
    Updated,
    /// Validation failed; nothing was written.
    Invalid(Vec<FieldError>),
}

/// Type-erased resource contract used by panel routing.
///
/// Implementations own their SeaORM entity generics; the panel only ever
/// handles this trait object.
#[async_trait]
pub trait ResourceOps: Send + Sync {
    /// URL slug, unique within a panel.
    fn slug(&self) -> &str;
    /// Display label.
    fn label(&self) -> &str;
    /// Configured page size.
    fn per_page(&self) -> u64;
    /// Declared table columns.
    fn table_columns(&self) -> Vec<ColumnView>;
    /// Declared form fields (without values).
    fn form_fields(&self) -> Vec<FieldView>;
    /// Section layout of the form, in render order. Defaults to one
    /// untitled section holding every declared field.
    fn form_sections(&self) -> Vec<FormSectionMeta> {
        vec![FormSectionMeta {
            title: None,
            description: None,
            field_names: self
                .form_fields()
                .into_iter()
                .map(|field| field.name)
                .collect(),
        }]
    }
    /// Whether `principal` may perform `action`.
    fn can(&self, principal: &UserClaims, action: Action) -> bool;

    /// Whether the list renders a search box (declared search columns).
    fn searchable(&self) -> bool {
        false
    }

    /// Fetch one page of records matching `query`.
    async fn list(&self, db: &DatabaseConnection, query: &ListQuery) -> AdminResult<RecordPage>;
    /// Find one record by primary-key string.
    async fn find(&self, db: &DatabaseConnection, id: &str) -> AdminResult<Option<RecordView>>;
    /// Insert a record from allowlisted form input.
    async fn create(&self, db: &DatabaseConnection, input: &FormInput) -> AdminResult<FormOutcome>;
    /// Update a record from allowlisted form input.
    async fn update(
        &self,
        db: &DatabaseConnection,
        id: &str,
        input: &FormInput,
    ) -> AdminResult<FormOutcome>;
    /// Delete a record by primary-key string.
    async fn delete(&self, db: &DatabaseConnection, id: &str) -> AdminResult<()>;

    /// Delete several records atomically: either all are removed or none.
    ///
    /// The default implementation is a plain loop; backends that can run a
    /// transaction override it so a bulk action never half-applies.
    async fn delete_many(&self, db: &DatabaseConnection, ids: &[String]) -> AdminResult<()> {
        for id in ids {
            self.delete(db, id).await?;
        }
        Ok(())
    }

    /// Rows for a CSV export, at most `limit`, in the default (primary-key)
    /// order.
    ///
    /// The default implementation pages through [`Self::list`]; backends that
    /// can seek by primary key override it to skip the COUNT and OFFSET work
    /// of every page.
    async fn export_rows(
        &self,
        db: &DatabaseConnection,
        limit: u64,
    ) -> AdminResult<Vec<RecordView>> {
        let mut rows = Vec::new();
        let mut page = 1;
        loop {
            let data = self
                .list(
                    db,
                    &ListQuery {
                        page,
                        per_page: MAX_PER_PAGE,
                        ..Default::default()
                    },
                )
                .await?;
            rows.extend(data.records);
            if page >= data.total_pages || rows.len() as u64 >= limit {
                break;
            }
            page += 1;
        }
        rows.truncate(limit as usize);
        Ok(rows)
    }

    /// Declared relations (static metadata for form rendering).
    fn relations(&self) -> Vec<RelationConfigView>;
    /// Search one relation's selectable records.
    async fn relation_options(
        &self,
        db: &DatabaseConnection,
        name: &str,
        query: &str,
    ) -> AdminResult<Vec<OptionView>>;
    /// Preview one related record by primary-key string.
    async fn relation_preview(
        &self,
        db: &DatabaseConnection,
        name: &str,
        id: &str,
    ) -> AdminResult<Option<OptionView>>;
    /// Whether `principal` may select related records for `name`.
    fn can_select_relation(&self, principal: &UserClaims, name: &str) -> bool;

    /// Declared has-many relations (static metadata).
    fn has_many_relations(&self) -> Vec<HasManyConfigView>;
    /// One page of related records for `parent_id`.
    async fn related_page(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        page: u64,
        per_page: u64,
        query: &str,
    ) -> AdminResult<RecordPage>;
    /// Search attachable records for a has-many relation.
    async fn attach_options(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        query: &str,
    ) -> AdminResult<Vec<OptionView>>;
    /// Attach an existing record to `parent_id` through the foreign key.
    async fn attach_related(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        related_id: &str,
    ) -> AdminResult<()>;

    /// Declared has-one relations (static metadata).
    fn has_one_relations(&self) -> Vec<HasOneConfigView>;
    /// The related record of a has-one relation, when present.
    async fn related_one(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
    ) -> AdminResult<Option<RecordView>>;
    /// Field metadata of a has-one relation's create/edit form.
    fn related_one_fields(&self, name: &str) -> AdminResult<Vec<FieldView>>;
    /// Create or update the related record of a has-one relation.
    async fn save_related_one(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        input: &FormInput,
    ) -> AdminResult<FormOutcome>;

    /// Declared many-to-many relations (static metadata).
    fn belongs_to_many_relations(&self) -> Vec<BelongsToManyConfigView>;
    /// Remove the link between `parent_id` and `related_id` (many-to-many).
    async fn detach_related(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        related_id: &str,
    ) -> AdminResult<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> FormInput {
        FormInput::from_pairs(vec![
            ("title".to_string(), "First".to_string()),
            ("tags".to_string(), "paid".to_string()),
            ("title".to_string(), "Second".to_string()),
            ("tags".to_string(), "paid".to_string()),
            ("tags".to_string(), "shipped".to_string()),
        ])
    }

    #[test]
    fn repeated_keys_are_preserved_in_order() {
        let input = input();
        assert_eq!(input.get_all("tags"), vec!["paid", "paid", "shipped"]);
        assert_eq!(input.get("title"), Some("Second"), "get keeps last-wins");
        assert_eq!(input.repeated_keys(), vec!["title", "tags"]);
        assert!(input.contains_key("tags"));
        assert!(!input.contains_key("missing"));
    }

    #[test]
    fn form_values_expose_single_and_multi_echo_back() {
        let values = input().to_form_values();
        assert_eq!(
            values.single.get("title").map(String::as_str),
            Some("Second")
        );
        assert_eq!(
            values.multi.get("tags").cloned().unwrap_or_default(),
            vec!["paid", "paid", "shipped"]
        );
    }

    #[test]
    fn repeater_rows_group_by_key_in_submission_order() {
        let input = FormInput::from_pairs(vec![
            ("items[u2][label]".into(), "Second".into()),
            ("items[u1][label]".into(), "First".into()),
            ("items[u2][qty]".into(), "2".into()),
            ("other".into(), "x".into()),
            ("items[u1][qty]".into(), "1".into()),
        ]);
        let rows = input.repeater_rows("items");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, "u2");
        assert_eq!(rows[1].0, "u1");
        assert_eq!(
            rows[0].1,
            vec![
                ("label".to_string(), "Second".to_string()),
                ("qty".to_string(), "2".to_string())
            ]
        );
    }

    #[test]
    fn from_hash_map_still_works_for_single_values() {
        let mut map = HashMap::new();
        map.insert("title".to_string(), "Hello".to_string());
        let input = FormInput::from(map);
        assert_eq!(input.get("title"), Some("Hello"));
        assert!(input.repeated_keys().is_empty());
    }
}
