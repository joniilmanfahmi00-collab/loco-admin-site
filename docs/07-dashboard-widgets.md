# 07. Dashboard and Widgets

## 7.1 Dashboard

A Panel may define a default dashboard composed of Widgets. The dashboard should be useful without forcing every application to build a custom frontend.

## 7.2 Widget contract

Illustrative API only:

```rust
pub struct UserSummary;

impl Widget for UserSummary {
    fn config() -> WidgetConfig {
        WidgetConfig::new("User summary")
            .width(WidgetWidth::Half)
    }

    async fn render(
        &self,
        context: &WidgetContext<'_>,
    ) -> Result<WidgetView, AdminError> {
        // Query through approved application/database services.
        todo!()
    }
}
```

The final trait must account for async trait support, object safety, error types, and request context lifetimes.

## 7.3 Initial widget types

- Statistic card.
- Recent records.
- Activity feed.
- Chart.
- Custom template widget.

Charting should remain optional. Do not ship a heavy charting runtime unless real requirements justify it.

## 7.4 Performance rules

- Widgets should have explicit query behavior.
- Avoid one unbounded query per widget.
- Allow lazy or deferred widget loading when useful.
- Set timeouts for slow widgets.
- Do not make one slow widget block the entire dashboard if independent rendering is feasible.
- Cache only data with a clear invalidation and authorization strategy.

## 7.5 Custom Pages

Pages provide a supported path for workflows that do not fit Resources. They should reuse the Panel layout, navigation, authorization, and component system.

## 7.6 Acceptance criteria

- A Panel can register a dashboard.
- Widgets can declare layout metadata.
- Widget rendering errors are isolated and logged safely.
- Widgets have a documented query and timeout strategy.
- Custom Pages can render full pages and HTMX fragments.
