//! Dashboard widgets.
//!
//! A widget renders one bounded piece of a dashboard. Rendering is isolated:
//! a widget that fails or times out degrades to an inline error placeholder
//! instead of failing the whole dashboard
//! (`docs/07-dashboard-widgets.md` §7.4).

use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use loco_rs::prelude::*;
use sea_orm::{IdenStatic, QuerySelect, Value};
use serde::Serialize;

use crate::error::{AdminError, AdminResult};
use crate::resource::{sea_orm_resource::value_display, Table};

/// How much horizontal space a widget asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetWidth {
    /// Full row.
    Full,
    /// Half row.
    Half,
}

/// A rendered widget, ready for the dashboard template.
#[derive(Debug, Clone, Serialize)]
pub struct WidgetRender {
    /// Widget title.
    pub title: String,
    /// Requested width.
    pub width: WidgetWidth,
    /// Trusted, pre-escaped HTML produced by the widget.
    pub html: String,
}

/// One dashboard widget.
#[async_trait]
pub trait WidgetOps: Send + Sync {
    /// Human-readable title.
    fn title(&self) -> &str;
    /// Requested width.
    fn width(&self) -> WidgetWidth {
        WidgetWidth::Full
    }
    /// Maximum time the dashboard waits for this widget.
    fn timeout(&self) -> Duration {
        Duration::from_secs(10)
    }
    /// Render the widget body as trusted HTML.
    ///
    /// Implementations must escape any database or user-derived text.
    async fn render(&self, db: &DatabaseConnection) -> AdminResult<String>;
}

/// Escape text for safe embedding in HTML.
pub(crate) fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Statistic card: total number of records of one entity.
pub struct StatisticCard<E>
where
    E: EntityTrait,
{
    title: String,
    width: WidgetWidth,
    _entity: std::marker::PhantomData<E>,
}

impl<E> StatisticCard<E>
where
    E: EntityTrait,
{
    /// A card titled `title` counting all records of `E`.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            width: WidgetWidth::Half,
            _entity: std::marker::PhantomData,
        }
    }

    /// Override the width.
    #[must_use]
    pub fn width(mut self, width: WidgetWidth) -> Self {
        self.width = width;
        self
    }
}

#[async_trait]
impl<E> WidgetOps for StatisticCard<E>
where
    E: EntityTrait + Send + Sync + 'static,
    E::Model: Send + Sync,
{
    fn title(&self) -> &str {
        &self.title
    }

    fn width(&self) -> WidgetWidth {
        self.width
    }

    async fn render(&self, db: &DatabaseConnection) -> AdminResult<String> {
        let count = E::find()
            .count(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        // The dashboard template already renders the widget title as the
        // card heading, so the body carries only the value.
        Ok(format!(
            r#"<div class="stat-card"><span class="stat-value">{count}</span></div>"#
        ))
    }
}

/// Recent-records widget: the newest N records of one entity as a small table.
pub struct RecentRecords<E>
where
    E: EntityTrait,
{
    title: String,
    width: WidgetWidth,
    order_by: E::Column,
    columns: Table<E::Column>,
    limit: u64,
}

impl<E> RecentRecords<E>
where
    E: EntityTrait,
{
    /// Newest records ordered by `order_by` (descending).
    #[must_use]
    pub fn new(title: impl Into<String>, order_by: E::Column) -> Self {
        Self {
            title: title.into(),
            width: WidgetWidth::Full,
            order_by,
            columns: Table::new(),
            limit: 5,
        }
    }

    /// Columns to show per record.
    #[must_use]
    pub fn columns(mut self, columns: Table<E::Column>) -> Self {
        self.columns = columns;
        self
    }

    /// Number of records (clamped to `1..=50`).
    #[must_use]
    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = limit.clamp(1, 50);
        self
    }

    /// Override the width.
    #[must_use]
    pub fn width(mut self, width: WidgetWidth) -> Self {
        self.width = width;
        self
    }
}

#[async_trait]
impl<E> WidgetOps for RecentRecords<E>
where
    E: EntityTrait + Send + Sync + 'static,
    E::Model: Send + Sync,
{
    fn title(&self) -> &str {
        &self.title
    }

    fn width(&self) -> WidgetWidth {
        self.width
    }

    async fn render(&self, db: &DatabaseConnection) -> AdminResult<String> {
        let models = E::find()
            .order_by_desc(self.order_by)
            .limit(self.limit)
            .all(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;

        let mut html = String::from("<table class=\"table widget-table\"><thead><tr>");
        for column in &self.columns.columns {
            html.push_str(&format!("<th>{}</th>", escape_html(&column.label)));
        }
        html.push_str("</tr></thead><tbody>");
        if models.is_empty() {
            html.push_str(&format!(
                "<tr><td colspan=\"{}\" class=\"muted\">No records yet.</td></tr>",
                self.columns.columns.len().max(1)
            ));
        }
        for model in &models {
            html.push_str("<tr>");
            for column in &self.columns.columns {
                html.push_str(&format!(
                    "<td>{}</td>",
                    escape_html(&value_display(&model.get(column.column)))
                ));
            }
            html.push_str("</tr>");
        }
        html.push_str("</tbody></table>");
        Ok(html)
    }
}

/// Maximum rows a chart widget scans (a single projected column) when
/// aggregating in memory. The cap is part of the widgets' explicit query
/// contract; a note is rendered whenever it is hit.
pub const MAX_CHART_SCAN: u64 = 5_000;

/// Display string of one JSON-projected column value (chart widgets read
/// a single column via `into_json`, independent of the column's type).
fn json_display(value: Option<&serde_json::Value>) -> String {
    match value {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// Unix timestamp of a JSON-projected timestamp string (RFC 3339, or a
/// naive `YYYY-MM-DD[ T]HH:MM:SS` treated as UTC).
fn json_timestamp(value: Option<&serde_json::Value>) -> Option<i64> {
    let text = value?.as_str()?;
    if let Ok(dt) = text.parse::<sea_orm::prelude::DateTimeUtc>() {
        return Some(dt.timestamp());
    }
    for format in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%d %H:%M:%S%.f"] {
        if let Ok(dt) = sea_orm::prelude::DateTime::parse_from_str(text, format) {
            return Some(dt.and_utc().timestamp());
        }
    }
    None
}

/// Extract a Unix timestamp from a timestamp-typed SeaORM value.
fn value_timestamp(value: &Value) -> Option<i64> {
    match value {
        Value::ChronoDateTimeUtc(Some(dt)) => Some(dt.timestamp()),
        Value::ChronoDateTimeWithTimeZone(Some(dt)) => Some(dt.timestamp()),
        Value::ChronoDateTime(Some(dt)) => Some(dt.and_utc().timestamp()),
        _ => None,
    }
}

/// Days since the Unix epoch for a civil date (Howard Hinnant's algorithm).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = i64::from((month + 9) % 12);
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Civil date (year, month, day) for days since the Unix epoch.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { y + 1 } else { y }, month, day)
}

/// Unix timestamp at the start of a UTC month.
fn month_start_timestamp(year: i64, month: u32) -> i64 {
    days_from_civil(year, month, 1) * 86_400
}

/// Short English month name (1 = January).
fn month_name(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

/// Month buckets for the last `months` UTC months ending with the month
/// containing `now`: (label, count) pairs in chronological order.
fn bucket_counts(timestamps: &[i64], now: i64, months: usize) -> Vec<(String, u64)> {
    let (mut year, mut month, _) = civil_from_days(now.div_euclid(86_400));
    // Step back to the first bucket's month.
    for _ in 1..months {
        if month == 1 {
            month = 12;
            year -= 1;
        } else {
            month -= 1;
        }
    }
    let mut buckets = Vec::with_capacity(months);
    for _ in 0..months {
        let start = month_start_timestamp(year, month);
        let (next_year, next_month) = if month == 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        };
        let end = month_start_timestamp(next_year, next_month);
        let count = timestamps
            .iter()
            .filter(|&&ts| ts >= start && ts < end)
            .count() as u64;
        buckets.push((format!("{} {year}", month_name(month)), count));
        year = next_year;
        month = next_month;
    }
    buckets
}

/// Count category values, keeping the top `limit` by count (ties broken by
/// label) and folding the rest into the returned remainder count.
fn count_categories(values: Vec<String>, limit: usize) -> (Vec<(String, u64)>, u64) {
    let mut counts: HashMap<String, u64> = HashMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    let mut sorted: Vec<(String, u64)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let remainder = if sorted.len() > limit {
        sorted.drain(limit..).map(|(_, count)| count).sum()
    } else {
        0
    };
    (sorted, remainder)
}

/// Human relative time for `ts` seen from `now` ("3 hours ago").
fn relative_time(now: i64, ts: i64) -> String {
    let diff = now.saturating_sub(ts);
    match diff {
        i64::MIN..=59 => "just now".to_string(),
        60..=3_599 => format!("{} min ago", diff / 60),
        3_600..=86_399 => format!("{} hr ago", diff / 3_600),
        86_400..=2_591_999 => format!("{} days ago", diff / 86_400),
        _ => {
            let (year, month, day) = civil_from_days(ts.div_euclid(86_400));
            format!("{} {day}, {year}", month_name(month))
        }
    }
}

/// Bar chart of record counts per distinct value of one column.
///
/// Aggregation is explicit and bounded: the widget scans at most
/// [`MAX_CHART_SCAN`] values of the single declared column (newest
/// ordering not implied; the scan is in primary storage order) and counts
/// in memory. When the cap is hit, a note under the chart says so.
pub struct CategoryChart<E>
where
    E: EntityTrait,
{
    title: String,
    width: WidgetWidth,
    column: E::Column,
    limit: usize,
    labels: HashMap<String, String>,
    _entity: std::marker::PhantomData<E>,
}

impl<E> CategoryChart<E>
where
    E: EntityTrait,
{
    /// Chart the distribution of `column`'s values across all records.
    #[must_use]
    pub fn new(title: impl Into<String>, column: E::Column) -> Self {
        Self {
            title: title.into(),
            width: WidgetWidth::Half,
            column,
            limit: 8,
            labels: HashMap::new(),
            _entity: std::marker::PhantomData,
        }
    }

    /// Maximum categories shown individually (clamped to `1..=20`); the
    /// rest are folded into "Other".
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit.clamp(1, 20);
        self
    }

    /// Display label for one raw value (e.g. `"true"` -> `"Published"`).
    #[must_use]
    pub fn value_label(mut self, value: impl Into<String>, label: impl Into<String>) -> Self {
        self.labels.insert(value.into(), label.into());
        self
    }

    /// Override the width.
    #[must_use]
    pub fn width(mut self, width: WidgetWidth) -> Self {
        self.width = width;
        self
    }
}

#[async_trait]
impl<E> WidgetOps for CategoryChart<E>
where
    E: EntityTrait + Send + Sync + 'static,
    E::Model: Send + Sync,
{
    fn title(&self) -> &str {
        &self.title
    }

    fn width(&self) -> WidgetWidth {
        self.width
    }

    async fn render(&self, db: &DatabaseConnection) -> AdminResult<String> {
        let rows = E::find()
            .select_only()
            .column(self.column)
            .order_by_asc(self.column)
            .limit(MAX_CHART_SCAN)
            .into_json()
            .all(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        if rows.is_empty() {
            return Ok("<p class=\"muted\">No data yet.</p>".to_string());
        }
        let capped = rows.len() as u64 >= MAX_CHART_SCAN;
        let key = self.column.as_str();
        let values: Vec<String> = rows
            .iter()
            .map(|row| {
                let value = json_display(row.get(key));
                // Nulls would otherwise render as a blank category.
                if value.is_empty() {
                    "(not set)".to_string()
                } else {
                    value
                }
            })
            .collect();
        let (categories, other) = count_categories(values, self.limit);
        let max = categories
            .iter()
            .map(|(_, count)| *count)
            .max()
            .unwrap_or(1)
            .max(1);

        let mut html = String::from("<ul class=\"bar-chart\">");
        for (raw, count) in &categories {
            let label = self.labels.get(raw).unwrap_or(raw);
            html.push_str(&format!(
                "<li class=\"bar-row\"><span class=\"bar-label\">{}</span><span class=\"bar-track\"><span class=\"bar-fill\" style=\"width:{}%\"></span></span><span class=\"bar-value\">{count}</span></li>",
                escape_html(label),
                count * 100 / max,
            ));
        }
        if other > 0 {
            html.push_str(&format!(
                "<li class=\"bar-row\"><span class=\"bar-label\">Other</span><span class=\"bar-track\"><span class=\"bar-fill bar-fill-other\" style=\"width:{}%\"></span></span><span class=\"bar-value\">{other}</span></li>",
                other * 100 / max,
            ));
        }
        html.push_str("</ul>");
        if capped {
            html.push_str(&format!(
                "<p class=\"chart-note muted\">Based on a scan of {MAX_CHART_SCAN} records.</p>"
            ));
        }
        Ok(html)
    }
}

/// Vertical bar chart of records created per month over the last N months.
///
/// Bounded like [`CategoryChart`]: one projected scan of at most
/// [`MAX_CHART_SCAN`] newest values of the date column, bucketed by UTC
/// month in memory. The date column must hold timestamp values.
pub struct RecordsOverTime<E>
where
    E: EntityTrait,
{
    title: String,
    width: WidgetWidth,
    date_column: E::Column,
    months: usize,
    _entity: std::marker::PhantomData<E>,
}

impl<E> RecordsOverTime<E>
where
    E: EntityTrait,
{
    /// Chart monthly record counts using `date_column` as the record date.
    #[must_use]
    pub fn new(title: impl Into<String>, date_column: E::Column) -> Self {
        Self {
            title: title.into(),
            width: WidgetWidth::Full,
            date_column,
            months: 6,
            _entity: std::marker::PhantomData,
        }
    }

    /// Number of monthly buckets (clamped to `1..=24`).
    #[must_use]
    pub fn months(mut self, months: usize) -> Self {
        self.months = months.clamp(1, 24);
        self
    }

    /// Override the width.
    #[must_use]
    pub fn width(mut self, width: WidgetWidth) -> Self {
        self.width = width;
        self
    }
}

#[async_trait]
impl<E> WidgetOps for RecordsOverTime<E>
where
    E: EntityTrait + Send + Sync + 'static,
    E::Model: Send + Sync,
{
    fn title(&self) -> &str {
        &self.title
    }

    fn width(&self) -> WidgetWidth {
        self.width
    }

    async fn render(&self, db: &DatabaseConnection) -> AdminResult<String> {
        let rows = E::find()
            .select_only()
            .column(self.date_column)
            .order_by_desc(self.date_column)
            .limit(MAX_CHART_SCAN)
            .into_json()
            .all(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        if rows.is_empty() {
            return Ok("<p class=\"muted\">No data yet.</p>".to_string());
        }
        let capped = rows.len() as u64 >= MAX_CHART_SCAN;
        let key = self.date_column.as_str();
        let timestamps: Vec<i64> = rows
            .iter()
            .filter_map(|row| json_timestamp(row.get(key)))
            .collect();
        if timestamps.is_empty() {
            return Err(AdminError::internal(
                "records-over-time widget requires a timestamp date column",
            ));
        }

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let buckets = bucket_counts(&timestamps, now, self.months);
        let max = buckets.iter().map(|(_, c)| *c).max().unwrap_or(0).max(1);
        let summary = buckets
            .iter()
            .map(|(label, count)| format!("{label}: {count}"))
            .collect::<Vec<_>>()
            .join(", ");

        let mut html = format!(
            "<div class=\"col-chart\" role=\"img\" aria-label=\"{}\"><div class=\"col-chart-bars\">",
            escape_html(&summary)
        );
        let last = buckets.len().saturating_sub(1);
        for (index, (label, count)) in buckets.iter().enumerate() {
            let height = if *count == 0 {
                0
            } else {
                (count * 100 / max).max(3)
            };
            html.push_str(&format!(
                "<div class=\"col-chart-col\"><span class=\"col-chart-value\">{count}</span><span class=\"col-chart-track\"><span class=\"col-chart-bar{}\" style=\"height:{height}%\"></span></span><span class=\"col-chart-label\">{}</span></div>",
                if index == last { " is-current" } else { "" },
                escape_html(label),
            ));
        }
        html.push_str("</div></div>");
        if capped {
            html.push_str(&format!(
                "<p class=\"chart-note muted\">Based on the newest {MAX_CHART_SCAN} records.</p>"
            ));
        }
        Ok(html)
    }
}

/// Activity feed: the newest records of one entity as a headline + meta
/// list, with relative timestamps.
///
/// Declare the timestamp column to order by, one headline column, and any
/// number of meta columns shown muted under the headline. Bounded by the
/// record limit (default 8, clamped to `1..=50`).
pub struct ActivityFeed<E>
where
    E: EntityTrait,
{
    title: String,
    width: WidgetWidth,
    order_by: E::Column,
    headline: Option<E::Column>,
    meta: Vec<E::Column>,
    limit: u64,
    _entity: std::marker::PhantomData<E>,
}

impl<E> ActivityFeed<E>
where
    E: EntityTrait,
{
    /// Feed of the newest records, ordered by `order_by` descending.
    #[must_use]
    pub fn new(title: impl Into<String>, order_by: E::Column) -> Self {
        Self {
            title: title.into(),
            width: WidgetWidth::Full,
            order_by,
            headline: None,
            meta: Vec::new(),
            limit: 8,
            _entity: std::marker::PhantomData,
        }
    }

    /// Column shown as each item's headline.
    #[must_use]
    pub fn headline(mut self, column: E::Column) -> Self {
        self.headline = Some(column);
        self
    }

    /// Columns shown muted under the headline (empties are skipped).
    #[must_use]
    pub fn meta(mut self, columns: Vec<E::Column>) -> Self {
        self.meta = columns;
        self
    }

    /// Number of records (clamped to `1..=50`).
    #[must_use]
    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = limit.clamp(1, 50);
        self
    }

    /// Override the width.
    #[must_use]
    pub fn width(mut self, width: WidgetWidth) -> Self {
        self.width = width;
        self
    }
}

#[async_trait]
impl<E> WidgetOps for ActivityFeed<E>
where
    E: EntityTrait + Send + Sync + 'static,
    E::Model: Send + Sync,
{
    fn title(&self) -> &str {
        &self.title
    }

    fn width(&self) -> WidgetWidth {
        self.width
    }

    async fn render(&self, db: &DatabaseConnection) -> AdminResult<String> {
        let models = E::find()
            .order_by_desc(self.order_by)
            .limit(self.limit)
            .all(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        if models.is_empty() {
            return Ok("<p class=\"muted\">No activity yet.</p>".to_string());
        }

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let mut html = String::from("<ul class=\"activity-feed\">");
        for model in &models {
            let headline = self
                .headline
                .map(|column| escape_html(&value_display(&model.get(column))))
                .unwrap_or_default();
            let mut meta: Vec<String> = self
                .meta
                .iter()
                .map(|column| value_display(&model.get(*column)))
                .filter(|value| !value.is_empty())
                .map(|value| escape_html(&value))
                .collect();
            let when = value_timestamp(&model.get(self.order_by))
                .map(|ts| relative_time(now, ts))
                .unwrap_or_else(|| value_display(&model.get(self.order_by)));
            if !when.is_empty() {
                meta.push(escape_html(&when));
            }
            html.push_str(&format!(
                "<li class=\"activity-item\"><span class=\"activity-dot\" aria-hidden=\"true\"></span><div class=\"activity-body\"><p class=\"activity-title\">{headline}</p><p class=\"activity-meta\">{}</p></div></li>",
                meta.join(" · "),
            ));
        }
        html.push_str("</ul>");
        Ok(html)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_conversions_round_trip() {
        for (y, m, d) in [(1970, 1, 1), (2026, 12, 18), (2024, 2, 29), (2000, 3, 1)] {
            assert_eq!(civil_from_days(days_from_civil(y, m, d)), (y, m, d));
        }
        assert_eq!(month_start_timestamp(1970, 1), 0);
    }

    #[test]
    fn buckets_count_the_last_months_in_order() {
        // 2026-12-18 12:00 UTC and one record in October.
        let now = month_start_timestamp(2026, 12) + 17 * 86_400 + 43_200;
        let october = month_start_timestamp(2026, 10) + 5 * 86_400;
        let buckets = bucket_counts(&[now, october, october], now, 3);
        assert_eq!(
            buckets,
            vec![
                ("Oct 2026".to_string(), 2),
                ("Nov 2026".to_string(), 0),
                ("Dec 2026".to_string(), 1),
            ]
        );
    }

    #[test]
    fn categories_fold_the_tail_into_a_remainder() {
        let values: Vec<String> = ["a", "b", "a", "c", "a", "b", "d"]
            .iter()
            .map(ToString::to_string)
            .collect();
        let (top, remainder) = count_categories(values, 2);
        assert_eq!(top, vec![("a".to_string(), 3), ("b".to_string(), 2)]);
        assert_eq!(remainder, 2);
    }

    #[test]
    fn relative_time_uses_friendly_units() {
        let now = month_start_timestamp(2026, 12);
        assert_eq!(relative_time(now, now - 30), "just now");
        assert_eq!(relative_time(now, now - 300), "5 min ago");
        assert_eq!(relative_time(now, now - 7_200), "2 hr ago");
        assert_eq!(relative_time(now, now - 172_800), "2 days ago");
        assert_eq!(relative_time(now, now - 7_862_400), "Sep 1, 2026");
    }
}
