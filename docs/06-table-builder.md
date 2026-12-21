# 06. Table Builder

## 6.1 Purpose

The Table Builder provides a consistent record-listing interface with bounded queries and predictable HTML output.

## 6.2 Column types

Initial candidates:
- Text.
- Badge.
- Boolean.
- Date/time.
- Number.
- Link.
- Custom rendered column.

Columns must not automatically expose every model attribute.

## 6.3 Query controls

- Pagination.
- Search.
- Sorting.
- Filters.
- Bulk selection.
- Row actions.

Each control must map to a known server-side query definition. Never accept arbitrary SQL fragments, column names, or sort expressions from the browser.

## 6.4 Pagination

- Default page size: 25 (configurable).
- Maximum page size: 100 (configurable).
- Use database pagination rather than loading all records.
- Consider cursor pagination for large or frequently changing datasets.
- Show total counts only when the count query is reasonably affordable or explicitly requested.

The defaults are starting proposals and should be validated through benchmarks and user testing.

## 6.5 Search and filtering

Search should be explicit per Resource. Define whether matching is exact, prefix, substring, or full-text. Avoid applying broad wildcard searches to every database column.

Filters should parse typed values and reject malformed input. Expensive filters may require indexes or application-specific query implementations.

## 6.6 Rendering

- Render only the current page of records.
- Avoid N+1 queries.
- Load only fields and relations needed for visible columns.
- Keep fragment responses small.
- Use stable row identifiers.
- Escape untrusted text by default.

## 6.7 HTMX behavior

Search, sort, filter, and pagination may update a table container through HTMX. The same endpoints should remain valid as normal HTTP requests where practical.

When a new request supersedes an old search request, client behavior should avoid stale results replacing newer results. Use request cancellation or request sequencing where appropriate.

## 6.8 Acceptance criteria

- Default pagination is bounded.
- Maximum page size is enforced server-side.
- Sort and filter keys are allowlisted.
- Search fields are explicitly configured.
- Table queries avoid known N+1 patterns.
- Empty, loading, validation, and error states are accessible.
- Fragment and full-page rendering produce equivalent data and authorization behavior.
