//! Explicit table column declarations.

use crate::resource::CellKind;

/// The set of columns a resource shows in list tables.
#[derive(Debug, Clone)]
pub struct Table<C> {
    /// Columns in render order.
    pub columns: Vec<TableColumn<C>>,
}

impl<C> Default for Table<C> {
    fn default() -> Self {
        Self {
            columns: Vec::new(),
        }
    }
}

impl<C> Table<C> {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a column.
    #[must_use]
    pub fn column(mut self, column: TableColumn<C>) -> Self {
        self.columns.push(column);
        self
    }
}

/// One table column: the entity column plus its presentation.
#[derive(Debug, Clone)]
pub struct TableColumn<C> {
    /// Entity column.
    pub column: C,
    /// Human-readable label.
    pub label: String,
    /// Presentation kind.
    pub kind: CellKind,
    /// Whether the list may be sorted by this column (explicit allowlist:
    /// only declared columns can ever reach the ORDER BY clause).
    pub sortable: bool,
}

impl<C> TableColumn<C> {
    fn new(column: C, label: impl Into<String>, kind: CellKind) -> Self {
        Self {
            column,
            label: label.into(),
            kind,
            sortable: false,
        }
    }

    /// A plain text column.
    pub fn text(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, CellKind::Text)
    }

    /// A column rendered as an inline badge.
    pub fn badge(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, CellKind::Badge)
    }

    /// A boolean column rendered as a check/cross.
    pub fn boolean(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, CellKind::Boolean)
    }

    /// A numeric column, right-aligned in the table.
    pub fn number(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, CellKind::Number)
    }

    /// A timestamp column, formatted as `YYYY-MM-DD HH:MM` (UTC).
    pub fn datetime(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, CellKind::DateTime)
    }

    /// A column whose value links to the record's detail page.
    pub fn link(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, CellKind::Link)
    }

    /// A rich text column: plain text in tables, sanitized HTML on the
    /// detail page.
    pub fn rich_text(column: C, label: impl Into<String>) -> Self {
        Self::new(column, label, CellKind::RichText)
    }

    /// Allow sorting the list by this column.
    #[must_use]
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }
}
