//! Explicit form field declarations.

use sea_orm::{ColumnTrait, ColumnType};
use serde::Serialize;

use crate::resource::{FieldView, SelectOption};
use crate::rich_text::RichTextPreset;
use crate::upload::UploadType;

/// Default maximum size of one uploaded file (5 MiB).
pub const DEFAULT_MAX_UPLOAD: u64 = 5 * 1024 * 1024;

/// Default maximum number of items of a repeater field.
pub const DEFAULT_MAX_REPEATER_ITEMS: usize = 20;

/// Toolbar controls a rich text field can enable (docs/16 §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RichTextTool {
    /// Bold.
    Bold,
    /// Italic.
    Italic,
    /// Underline.
    Underline,
    /// Strikethrough.
    Strike,
    /// Heading level 1.
    Heading1,
    /// Heading level 2.
    Heading2,
    /// Heading level 3.
    Heading3,
    /// Bullet list.
    BulletList,
    /// Ordered list.
    OrderedList,
    /// Blockquote.
    Blockquote,
    /// Horizontal rule.
    HorizontalRule,
    /// Hyperlink.
    Link,
    /// Undo.
    Undo,
    /// Redo.
    Redo,
}

impl RichTextTool {
    /// Stable command name shared with the editor adapter.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::Underline => "underline",
            Self::Strike => "strike",
            Self::Heading1 => "heading1",
            Self::Heading2 => "heading2",
            Self::Heading3 => "heading3",
            Self::BulletList => "bullet_list",
            Self::OrderedList => "ordered_list",
            Self::Blockquote => "blockquote",
            Self::HorizontalRule => "horizontal_rule",
            Self::Link => "link",
            Self::Undo => "undo",
            Self::Redo => "redo",
        }
    }

    /// Visible short glyph (always paired with an accessible label).
    #[must_use]
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Bold => "B",
            Self::Italic => "I",
            Self::Underline => "U",
            Self::Strike => "S",
            Self::Heading1 => "H1",
            Self::Heading2 => "H2",
            Self::Heading3 => "H3",
            Self::BulletList => "\u{2022}",
            Self::OrderedList => "1.",
            Self::Blockquote => "\u{201C}",
            Self::HorizontalRule => "\u{2014}",
            Self::Link => "\u{2197}",
            Self::Undo => "\u{21B6}",
            Self::Redo => "\u{21B7}",
        }
    }

    /// Accessible label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Bold => "Bold",
            Self::Italic => "Italic",
            Self::Underline => "Underline",
            Self::Strike => "Strikethrough",
            Self::Heading1 => "Heading 1",
            Self::Heading2 => "Heading 2",
            Self::Heading3 => "Heading 3",
            Self::BulletList => "Bullet list",
            Self::OrderedList => "Ordered list",
            Self::Blockquote => "Blockquote",
            Self::HorizontalRule => "Horizontal rule",
            Self::Link => "Link",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
        }
    }
}

/// The P0 toolbar from docs/16 §3.2.
#[must_use]
pub fn default_rich_text_toolbar() -> Vec<RichTextTool> {
    vec![
        RichTextTool::Bold,
        RichTextTool::Italic,
        RichTextTool::Underline,
        RichTextTool::Strike,
        RichTextTool::Heading1,
        RichTextTool::Heading2,
        RichTextTool::Heading3,
        RichTextTool::BulletList,
        RichTextTool::OrderedList,
        RichTextTool::Blockquote,
        RichTextTool::Link,
        RichTextTool::Undo,
        RichTextTool::Redo,
    ]
}

/// One subfield of a [`FormField::repeater`] group.
///
/// Subfields are named keys, not entity columns: a repeater stores a JSON
/// array of objects keyed by these names.
#[derive(Debug, Clone)]
pub struct RepeaterField {
    /// Submitted key inside each item (`items[uuid][name]`).
    pub name: String,
    /// Human-readable label.
    pub label: String,
    /// Input kind (relation, file and repeater kinds are not allowed).
    pub kind: FieldKind,
    /// Whether a value is mandatory per item.
    pub required: bool,
    /// Choices for select/radio subfields.
    pub options: Vec<(String, String)>,
}

impl RepeaterField {
    fn new(name: impl Into<String>, label: impl Into<String>, kind: FieldKind) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            kind,
            required: false,
            options: Vec::new(),
        }
    }

    /// A text subfield.
    pub fn text(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(name, label, FieldKind::Text)
    }

    /// An email subfield.
    pub fn email(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(name, label, FieldKind::Email)
    }

    /// A numeric subfield.
    pub fn number(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(name, label, FieldKind::Number)
    }

    /// A multi-line subfield.
    pub fn textarea(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(name, label, FieldKind::Textarea)
    }

    /// A date subfield (`YYYY-MM-DD`).
    pub fn date(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(name, label, FieldKind::Date)
    }

    /// A checkbox subfield (stores `true` when checked).
    pub fn checkbox(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(name, label, FieldKind::Checkbox)
    }

    /// A select subfield with explicit choices.
    pub fn select(
        name: impl Into<String>,
        label: impl Into<String>,
        options: Vec<(impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let mut field = Self::new(name, label, FieldKind::Select);
        field.options = options
            .into_iter()
            .map(|(value, label)| (value.into(), label.into()))
            .collect();
        field
    }

    /// Mark the subfield as mandatory per item.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }
}

/// The set of fields a resource exposes on create/edit forms, grouped into
/// sections.
///
/// `Form::new().field(..)` keeps working unchanged: fields land in an
/// implicit, untitled first section. `Form::section(title)` starts a new
/// titled section for the fields declared after it.
#[derive(Debug, Clone)]
pub struct Form<C> {
    /// Sections in render order.
    pub sections: Vec<FormSection<C>>,
}

/// One group of form fields with an optional heading and description.
#[derive(Debug, Clone)]
pub struct FormSection<C> {
    /// Optional section heading.
    pub title: Option<String>,
    /// Optional supporting text under the heading.
    pub description: Option<String>,
    /// Fields in render order.
    pub fields: Vec<FormField<C>>,
}

impl<C> Default for FormSection<C> {
    fn default() -> Self {
        Self {
            title: None,
            description: None,
            fields: Vec::new(),
        }
    }
}

impl<C> Default for Form<C> {
    fn default() -> Self {
        Self {
            sections: Vec::new(),
        }
    }
}

impl<C> Form<C> {
    /// An empty form.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a field to the current (last) section, starting an untitled
    /// section when none exists yet.
    #[must_use]
    pub fn field(mut self, field: FormField<C>) -> Self {
        if self.sections.is_empty() {
            self.sections.push(FormSection::default());
        }
        if let Some(section) = self.sections.last_mut() {
            section.fields.push(field);
        }
        self
    }

    /// Start a new titled section; later fields belong to it.
    #[must_use]
    pub fn section(mut self, title: impl Into<String>) -> Self {
        self.sections.push(FormSection {
            title: Some(title.into()),
            description: None,
            fields: Vec::new(),
        });
        self
    }

    /// Supporting text for the current (last) section.
    #[must_use]
    pub fn section_description(mut self, description: impl Into<String>) -> Self {
        if let Some(section) = self.sections.last_mut() {
            section.description = Some(description.into());
        }
        self
    }

    /// Every declared field, in render order.
    pub fn fields(&self) -> impl Iterator<Item = &FormField<C>> {
        self.sections
            .iter()
            .flat_map(|section| section.fields.iter())
    }
}

/// Layout metadata of one form section, without field values.
#[derive(Debug, Clone, Serialize)]
pub struct FormSectionMeta {
    /// Optional section heading.
    pub title: Option<String>,
    /// Optional supporting text.
    pub description: Option<String>,
    /// Names of the fields in this section, in render order.
    pub field_names: Vec<String>,
}

/// Width of a field inside the form grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldSpan {
    /// Full width of the form.
    #[default]
    Full,
    /// Half width: one of two columns, stacking on narrow screens.
    Half,
}

/// One form field: the entity column plus its input behavior.
#[derive(Debug, Clone)]
pub struct FormField<C> {
    /// Entity column.
    pub column: C,
    /// Human-readable label.
    pub label: String,
    /// Input kind.
    pub kind: FieldKind,
    /// Whether a value is mandatory.
    pub required: bool,
    /// Optional help text shown under the control.
    pub hint: Option<String>,
    /// Choices for `FieldKind::Select` as (value, label) pairs.
    pub options: Vec<(String, String)>,
    /// Width inside the form grid.
    pub span: FieldSpan,
    /// Accepted file types of a file field (empty means nothing accepted).
    pub accept: Vec<UploadType>,
    /// Maximum size of one uploaded file, in bytes.
    pub max_size: u64,
    /// Subfields of a repeater field.
    pub subfields: Vec<RepeaterField>,
    /// Maximum number of items of a repeater field.
    pub max_items: usize,
    /// Enabled toolbar controls of a rich text field.
    pub toolbar: Vec<RichTextTool>,
    /// Sanitizer preset of a rich text field.
    pub preset: RichTextPreset,
}

impl<C> FormField<C> {
    fn new(column: C, label: impl Into<String>, kind: FieldKind) -> Self {
        Self {
            column,
            label: label.into(),
            kind,
            required: false,
            hint: None,
            options: Vec::new(),
            span: FieldSpan::Full,
            accept: Vec::new(),
            max_size: DEFAULT_MAX_UPLOAD,
            subfields: Vec::new(),
            max_items: DEFAULT_MAX_REPEATER_ITEMS,
            toolbar: default_rich_text_toolbar(),
            preset: RichTextPreset::Default,
        }
    }

    /// A single-line text input.
    pub fn text(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Text)
    }

    /// An email input.
    pub fn email(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Email)
    }

    /// A password input.
    pub fn password(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Password)
    }

    /// A numeric input.
    pub fn number(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Number)
    }

    /// A multi-line text input.
    pub fn textarea(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Textarea)
    }

    /// A checkbox input.
    pub fn checkbox(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Checkbox)
    }

    /// A date input (`YYYY-MM-DD`).
    pub fn date(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Date)
    }

    /// A date-and-time input (`YYYY-MM-DDTHH:MM`), parsed server-side into
    /// date/timestamp columns.
    pub fn datetime(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::DateTimeLocal)
    }

    /// A time-of-day input (`HH:MM`) for time columns.
    pub fn time(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Time)
    }

    /// A radio group with explicit (value, label) choices.
    pub fn radio(
        column: C,
        label: impl Into<String>,
        options: Vec<(impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let mut field = Self::new(column, label, FieldKind::Radio);
        field.options = options
            .into_iter()
            .map(|(value, label)| (value.into(), label.into()))
            .collect();
        field
    }

    /// A color picker (`#RRGGBB`) for string columns.
    pub fn color(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Color)
    }

    /// A hidden input carrying the record's current value (never rendered
    /// visibly; still validated server-side like any other field).
    pub fn hidden(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Hidden)
    }

    /// A monospace JSON editor for JSON columns; the submitted text is
    /// parsed (and rejected with a field error when invalid) before it can
    /// reach the database.
    pub fn json(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Json)
    }

    /// A file input storing the uploaded file's name in a string column.
    ///
    /// Nothing is accepted until `.accept(..)` declares the allowed types;
    /// the uploaded content's signature must match one of them and its
    /// original name is never used for storage.
    pub fn file(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::File)
    }

    /// A repeatable group of subfields stored as a JSON array of objects.
    ///
    /// Declare the group with `.fields(..)`; every item is submitted as
    /// `{column}[{item key}][{subfield}]` and validated per item. Only JSON
    /// columns may be targeted.
    pub fn repeater(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::Repeater)
    }

    /// Rich text editor storing sanitized HTML in a string column.
    ///
    /// The submitted HTML is always sanitized server-side against the
    /// field's preset before persistence; the toolbar only affects the
    /// writing experience.
    pub fn rich_text(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, FieldKind::RichText)
    }

    /// Toolbar controls of a rich text field (defaults to the P0 set).
    #[must_use]
    pub fn toolbar(mut self, tools: Vec<RichTextTool>) -> Self {
        self.toolbar = tools;
        self
    }

    /// Sanitizer preset of a rich text field.
    #[must_use]
    pub fn preset(mut self, preset: RichTextPreset) -> Self {
        self.preset = preset;
        self
    }

    /// Subfields of a repeater field.
    #[must_use]
    pub fn fields(mut self, fields: Vec<RepeaterField>) -> Self {
        self.subfields = fields;
        self
    }

    /// Maximum number of repeater items (clamped to `1..=100`).
    #[must_use]
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = max.clamp(1, 100);
        self
    }

    /// A checkbox list with explicit (value, label) choices, stored as a
    /// JSON array. Only JSON columns may be targeted (checked when the form
    /// is declared); every submitted value must be one of these options.
    pub fn multi_select(
        column: C,
        label: impl Into<String>,
        options: Vec<(impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let mut field = Self::new(column, label, FieldKind::MultiSelect);
        field.options = options
            .into_iter()
            .map(|(value, label)| (value.into(), label.into()))
            .collect();
        field
    }

    /// A select input with explicit (value, label) choices. An empty
    /// submitted value means "no selection" unless the field is required;
    /// values are still validated against the column type server-side.
    pub fn select(
        column: C,
        label: impl Into<String>,
        options: Vec<(impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let mut field = Self::new(column, label, FieldKind::Select);
        field.options = options
            .into_iter()
            .map(|(value, label)| (value.into(), label.into()))
            .collect();
        field
    }

    /// Mark the field as mandatory.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Attach help text shown under the control (associated with it via
    /// `aria-describedby` in the form templates).
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Occupy half of the form grid (pairs with another half field on wide
    /// screens; always full width on narrow ones).
    #[must_use]
    pub fn half(mut self) -> Self {
        self.span = FieldSpan::Half;
        self
    }

    /// Accepted file types of a file field (signatures are validated, not
    /// client MIME types).
    #[must_use]
    pub fn accept(mut self, types: Vec<UploadType>) -> Self {
        self.accept = types;
        self
    }

    /// Maximum size of one uploaded file, in bytes (clamped to the hard
    /// request cap in `upload::MAX_UPLOAD_BYTES`).
    #[must_use]
    pub fn max_size(mut self, bytes: u64) -> Self {
        self.max_size = bytes.min(crate::upload::MAX_UPLOAD_BYTES as u64);
        self
    }
}

impl<C> FormField<C>
where
    C: ColumnTrait,
{
    /// Render this declaration as a template-ready field view (no value).
    pub(crate) fn view(&self) -> FieldView {
        FieldView {
            name: self.column.as_str().to_string(),
            label: self.label.clone(),
            kind: self.kind,
            required: self.required,
            value: None,
            checked: false,
            error: None,
            hint: self.hint.clone(),
            span: self.span,
            values: Vec::new(),
            accept: self
                .accept
                .iter()
                .map(|kind| kind.mime().to_string())
                .collect(),
            max_size: self.max_size,
            toolbar: self
                .toolbar
                .iter()
                .map(|tool| crate::resource::RichTextToolView {
                    command: tool.as_str().to_string(),
                    glyph: tool.glyph().to_string(),
                    label: tool.label().to_string(),
                })
                .collect(),
            preset: self.preset.as_str().to_string(),
            subfields: self
                .subfields
                .iter()
                .map(|subfield| crate::resource::RepeaterSubfieldView {
                    name: subfield.name.clone(),
                    label: subfield.label.clone(),
                    kind: subfield.kind,
                    required: subfield.required,
                    options: subfield
                        .options
                        .iter()
                        .map(|(value, label)| SelectOption {
                            value: value.clone(),
                            label: label.clone(),
                        })
                        .collect(),
                })
                .collect(),
            rows: Vec::new(),
            max_items: self.max_items,
            options: self
                .options
                .iter()
                .map(|(value, label)| SelectOption {
                    value: value.clone(),
                    label: label.clone(),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy)]
    enum Column {
        Title,
        Body,
    }

    #[test]
    fn fields_flow_into_sections_in_order() {
        let form = Form::new()
            .field(FormField::text(Column::Title, "Title"))
            .section("Content")
            .section_description("The main text.")
            .field(FormField::textarea(Column::Body, "Body"));

        assert_eq!(form.sections.len(), 2);
        assert_eq!(form.sections[0].title, None);
        assert_eq!(form.sections[1].title.as_deref(), Some("Content"));
        assert_eq!(
            form.sections[1].description.as_deref(),
            Some("The main text.")
        );
        assert_eq!(form.fields().count(), 2);
    }

    #[test]
    fn field_span_defaults_full_and_half_is_opt_in() {
        let full = FormField::text(Column::Title, "Title");
        let half = FormField::text(Column::Body, "Body").half();
        assert_eq!(full.span, FieldSpan::Full);
        assert_eq!(half.span, FieldSpan::Half);
    }
}

/// Input kinds supported by the MVP form builder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    /// Single-line text.
    Text,
    /// Email address.
    Email,
    /// Password (never echoed back).
    Password,
    /// Number.
    Number,
    /// Multi-line text.
    Textarea,
    /// Checkbox.
    Checkbox,
    /// Date (`YYYY-MM-DD`).
    Date,
    /// Date and time (`YYYY-MM-DDTHH:MM`).
    #[serde(rename = "datetime-local")]
    DateTimeLocal,
    /// Time of day (`HH:MM`).
    Time,
    /// Select from declared options.
    Select,
    /// Radio group from declared options.
    Radio,
    /// Color picker (`#RRGGBB`).
    Color,
    /// Hidden input.
    Hidden,
    /// Monospace JSON editor, validated server-side.
    Json,
    /// Checkbox list of declared options, stored as a JSON array.
    MultiSelect,
    /// File input, stored as the generated file name in a string column.
    File,
    /// Repeatable group of subfields, stored as a JSON array.
    Repeater,
    /// Rich text editor with server-side HTML sanitization.
    RichText,
}

impl FieldKind {
    /// HTML input type / template discriminator.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Password => "password",
            Self::Number => "number",
            Self::Textarea => "textarea",
            Self::Checkbox => "checkbox",
            Self::Date => "date",
            Self::DateTimeLocal => "datetime-local",
            Self::Time => "time",
            Self::Select => "select",
            Self::Radio => "radio",
            Self::Color => "color",
            Self::Hidden => "hidden",
            Self::Json => "json",
            Self::MultiSelect => "multi_select",
            Self::File => "file",
            Self::Repeater => "repeater",
            Self::RichText => "rich_text",
        }
    }
}

impl<C> Form<C>
where
    C: ColumnTrait,
{
    /// Panic on declarations the storage cannot honor (fail early at
    /// startup, like duplicate panel slugs): a multi-select field must
    /// target a JSON column, since a scalar column holds one value.
    pub(crate) fn validate(&self) {
        for field in self.fields() {
            let column_def = field.column.def();
            let column_type = column_def.get_column_type();
            if field.kind == FieldKind::MultiSelect
                && !matches!(column_type, ColumnType::Json | ColumnType::JsonBinary)
            {
                panic!(
                    "loco-admin: multi-select field `{}` must target a JSON column",
                    field.column.as_str()
                );
            }
            if field.kind == FieldKind::File {
                assert!(
                    !field.accept.is_empty(),
                    "loco-admin: file field `{}` must declare .accept(..) - nothing is accepted by default",
                    field.column.as_str()
                );
                assert!(
                    matches!(
                        column_type,
                        ColumnType::Char(_) | ColumnType::String(_) | ColumnType::Text
                    ),
                    "loco-admin: file field `{}` must target a string column (it stores the generated file name)",
                    field.column.as_str()
                );
            }
            if field.kind == FieldKind::RichText {
                assert!(
                    matches!(
                        column_type,
                        ColumnType::Char(_) | ColumnType::String(_) | ColumnType::Text
                    ),
                    "loco-admin: rich text field `{}` must target a string column (it stores sanitized HTML)",
                    field.column.as_str()
                );
            }
            if field.kind == FieldKind::Repeater {
                assert!(
                    matches!(column_type, ColumnType::Json | ColumnType::JsonBinary),
                    "loco-admin: repeater field `{}` must target a JSON column",
                    field.column.as_str()
                );
                assert!(
                    !field.subfields.is_empty(),
                    "loco-admin: repeater field `{}` must declare .fields(..)",
                    field.column.as_str()
                );
                let mut seen = std::collections::HashSet::new();
                for subfield in &field.subfields {
                    assert!(
                        !subfield.name.is_empty(),
                        "loco-admin: repeater subfields of `{}` need a name",
                        field.column.as_str()
                    );
                    assert!(
                        seen.insert(subfield.name.as_str()),
                        "loco-admin: duplicate repeater subfield `{}` in `{}`",
                        subfield.name,
                        field.column.as_str()
                    );
                    assert!(
                        matches!(
                            subfield.kind,
                            FieldKind::Text
                                | FieldKind::Email
                                | FieldKind::Number
                                | FieldKind::Textarea
                                | FieldKind::Date
                                | FieldKind::Checkbox
                                | FieldKind::Select
                        ),
                        "loco-admin: repeater subfield `{}` uses an unsupported kind",
                        subfield.name
                    );
                    if matches!(subfield.kind, FieldKind::Select) {
                        assert!(
                            !subfield.options.is_empty(),
                            "loco-admin: select subfield `{}` needs options",
                            subfield.name
                        );
                    }
                }
            }
        }
    }
}
