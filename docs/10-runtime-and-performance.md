# 10. Runtime and Performance

## 10.1 Objective

Keep server and browser resource use predictable under normal and elevated load. Rust memory safety does not eliminate memory pressure, excessive allocations, slow queries, or logical leaks.

## 10.2 Important clarification

HTMX does not store an ever-growing HTML history on the Loco server. The normal lifecycle is:

1. Receive request.
2. Execute handler and queries.
3. Render HTML into a response body.
4. Send response.
5. Release request-scoped values when no longer referenced.

Memory growth should be investigated through retained state, caches, query results, concurrency, long-lived connections, task lifetimes, or actual leaks. An HTML cleanup/garbage-collector subsystem is not a default requirement.

## 10.3 Server-side controls

### Bounded concurrency
Set limits for expensive operations and database-bound work. Use backpressure rather than allowing unlimited work to queue in memory.

### Request timeout
Define sensible timeouts for request processing, database operations, and external services. Timeouts must not leave partially completed mutations in an inconsistent state.

### Bounded queries
- Enforce pagination limits.
- Avoid loading all rows.
- Select only required columns where practical.
- Avoid N+1 queries.
- Bound bulk action size.

### Bounded caches
Every cache needs:
- Maximum capacity or memory budget.
- TTL or invalidation policy.
- Key scoping that accounts for tenant and authorization.
- Metrics for hit/miss/eviction.
- A clear rule for sensitive data.

### Response size
Avoid rendering huge tables or embedding large datasets into HTML. Consider response-size limits for exports and large forms.

### Connection lifecycle
Use the selected database pool's limits and timeouts. Do not create an unbounded pool per request.

### Background work
Move genuinely long-running tasks to background jobs where appropriate. Bound queue size and concurrency. Ensure task errors and shutdown behavior are observable.

## 10.4 Browser-side controls

- Avoid polling more frequently than the product requires.
- Pause polling when the page is hidden where practical.
- Cancel stale requests.
- Keep DOM swaps narrow.
- Clean up custom timers, observers, and event listeners.
- Avoid keeping detached DOM trees referenced by global state.
- Use pagination or virtualization only when the actual interaction requires it.

## 10.5 Realtime strategy

Choose transport by need:
- Polling: simple, low-frequency refresh.
- SSE: one-way server-to-browser updates.
- WebSocket: bidirectional communication or sustained interactive sessions.

Do not create a WebSocket subsystem merely to make a dashboard feel realtime. Define connection limits, heartbeat, reconnect backoff, authorization, and cleanup before enabling persistent connections.

## 10.6 Streaming

Streaming can reduce buffering for large responses, but adds complexity around error handling, headers, cancellation, and partial output. It should be introduced only for endpoints where measurements show a benefit, such as large exports. Ordinary admin table fragments should remain bounded and straightforward.

## 10.7 Runtime Guard

Proposed subsystem, not necessarily a separate crate:
- Concurrency limits.
- Request and query timeouts.
- Cache bounds.
- Upload and export limits.
- Bulk action limits.
- Optional response-size limits.
- Metrics and structured logs.

## 10.8 Observability

Expose or integrate metrics for:
- Request count, duration, and status.
- Active requests and rejected/queued work.
- Database query duration and pool utilization.
- Render duration and response size.
- Cache hit/miss/eviction.
- Active SSE/WebSocket connections, if enabled.
- Background job duration and failures.
- Process memory and CPU via host observability tools.

Avoid high-cardinality labels such as raw user IDs or record IDs.

## 10.9 Performance acceptance criteria

Before a release:
- Establish a reproducible baseline workload.
- Measure full-page and fragment render latency.
- Measure query count and response size for representative Resources.
- Test concurrent reads and writes.
- Run a sustained/soak test.
- Record memory behavior over time.
- Verify bounded behavior at configured limits.
- Publish hardware, database, dataset, and runtime details with benchmark results.

Do not publish unsupported performance claims such as “zero memory leak” or “fastest Rust admin framework.”
