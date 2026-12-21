# 13. Testing and Benchmarking

## 13.1 Testing layers

### Unit tests
- Configuration validation.
- Field and column metadata.
- Query parameter parsing.
- Policy decisions.
- Pagination bounds.
- Action registration.

### Integration tests
- Panel route mounting.
- Authentication integration.
- Resource CRUD.
- Validation errors.
- HTMX fragment responses.
- Full-page responses.
- Record-level authorization.
- CSRF behavior.
- Database transaction behavior.

### Browser tests
- HTMX swaps.
- Alpine state and teardown.
- Modal and dropdown keyboard behavior.
- Form errors.
- Repeated fragment replacement without duplicate listeners or polling.
- Responsive layout and accessibility basics.

### Security tests
Use the threat cases listed in `11-security.md`.

## 13.2 Benchmark scenarios

At minimum:
1. Full dashboard render with representative widgets.
2. Resource index with 25 records.
3. Resource index with filters and sorting.
4. Create/edit form rendering.
5. HTMX fragment refresh.
6. Concurrent read requests.
7. Concurrent mutations.
8. Sustained mixed workload.
9. Large export if export is supported.

## 13.3 Measurement

Record:
- Throughput.
- p50, p95, and p99 latency.
- CPU utilization.
- RSS/process memory.
- Allocations if practical.
- Database query count and duration.
- Response bytes.
- Error and timeout rates.

Document environment, hardware, OS, Rust version, dependency versions, database version, schema, dataset size, and benchmark command.

## 13.4 Soak testing

Run a sustained workload long enough to expose trends. Observe memory after warm-up and distinguish allocator retention from unbounded growth. A stable RSS plateau is not the same as a leak, and a short benchmark cannot prove absence of leaks.

## 13.5 CI quality gates

- Format and lint.
- Unit and integration tests.
- Security-sensitive tests.
- Build example application.
- Frontend build reproducibility.
- Dependency audit where tooling is available.
- Benchmark smoke tests, with strict performance thresholds added only after stable baselines exist.
