---
title: Auditing
description: Observe successful resource mutations with the Audit hook and record them in your own storage.
---

Auditing lets the host application observe changes made through a panel. Loco Admin calls an `Audit` implementation after successful resource mutations; the default `NoopAudit` does nothing. Audit records are application data — where they live, who may read them and how long they are kept are your decisions.

## Install an audit hook

Implement `Audit` and install it on the panel with `.audit(..)`:

```rust
use async_trait::async_trait;
use loco_admin::{Audit, AuditEvent};

pub struct DbAudit;

#[async_trait]
impl Audit for DbAudit {
    async fn record(&self, db: &DatabaseConnection, event: &AuditEvent) {
        // Map the event into your own table. See the complete example below.
    }
}

Panel::new(config)
    .access(AdminsOnly)
    .audit(DbAudit)
```

`Panel::audit` replaces the hook for that panel; the default is `NoopAudit`. Each panel has its own hook, so install one on every panel whose mutations you want to observe.

The trait has one method. It returns `()` rather than a result: audit problems must not turn a successful mutation into a failed request. Catch and log your own errors.

```rust
#[async_trait]
pub trait Audit: Send + Sync {
    async fn record(&self, db: &DatabaseConnection, event: &AuditEvent);
}
```

## What an event contains

```rust
pub struct AuditEvent {
    pub actor_pid: String,
    pub action: AuditAction,
    pub resource: String,
    pub record_id: Option<String>,
    pub outcome: AuditOutcome,
}
```

| Field | Meaning |
| --- | --- |
| `actor_pid` | The authenticated principal's `pid` from the host JWT |
| `action` | `AuditAction::Create`, `Update` or `Delete`; `as_str()` returns `create`, `update` or `delete` |
| `resource` | The resource **slug** that owns the mutation |
| `record_id` | The owning record's primary-key string when known |
| `outcome` | `AuditOutcome::Success` or `Failure`; `as_str()` returns `success` or `failure` |

The event deliberately does **not** include submitted field values, passwords, file contents or other secrets. It also has no timestamp or IP address: add those in your implementation when you persist the event.

## When events are emitted

| Panel action | Event |
| --- | --- |
| Create a record | `Create`, resource slug, new record id |
| Update a record | `Update`, resource slug, record id |
| Delete one record | `Delete`, resource slug, record id |
| Bulk delete | One `Delete` per selected id, after the batch commits |
| Attach or detach a has-many or many-to-many relation | `Update`, owning resource slug, parent record id |
| Create or update a has-one related record | `Update`, owning resource slug, parent record id |
| Change a belongs-to selection | Part of the form submission's `Create` or `Update` event |

Events are emitted after the database write succeeds. Bulk delete emits all of its events only after its transaction commits, so a rolled-back batch produces no audit events. Validation failures, denied requests, not-found lookups, reads and failed database writes produce no event. The built-in emit sites in 0.2 pass `AuditOutcome::Success`; the `Failure` variant exists in the enum for extensions.

Attaching a tag and detaching it again are two `Update` events on the parent, not a separate relation-audit schema; the related id is not in `AuditEvent`. If you need before/after values or the related id, you currently need to record that in your domain code or extend the event contract.

## Persisting events

The spike application keeps an `audit_logs` table and implements the hook like this:

```rust
use async_trait::async_trait;
use loco_admin::{Audit, AuditEvent};
use loco_rs::prelude::*;
use sea_orm::{ActiveModelTrait, Set};

pub struct DbAudit;

#[async_trait]
impl Audit for DbAudit {
    async fn record(&self, db: &DatabaseConnection, event: &AuditEvent) {
        let now = chrono::Utc::now().into();
        let row = audit_logs::ActiveModel {
            actor_pid: Set(Some(event.actor_pid.clone())),
            action: Set(Some(event.action.as_str().to_string())),
            resource: Set(Some(event.resource.clone())),
            record_id: Set(event.record_id.clone()),
            outcome: Set(Some(event.outcome.as_str().to_string())),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };

        if let Err(err) = row.insert(db).await {
            // Never propagate an audit failure to the admin request.
            tracing::error!(error = %err, "failed to persist audit log");
        }
    }
}
```

Grant the application's database user only the access it needs; an audit table is a log, not a place to copy form payloads containing secrets. `AuditEvent` is serializable, so forwarding it to another sink uses the same field names.

Because the hook is awaited in the request path, keep each `record` call fast. An audit write is not part of a wider transaction with the business write: for example, if persisting the audit row fails, the record has still changed. If you require stronger delivery guarantees, use your own outbox or durable sink behind the hook; Loco Admin adds no background worker.

## What is not audited automatically

Audit hooks cover successful **resource mutations**. They do not record sign-in/sign-out, failed requests, page renders, dashboard widget queries or changes your own code makes outside Loco Admin. Add explicit domain events in those handlers if they matter to your audit policy.

## Reading the audit trail

There is no built-in audit viewer. Query your table from a custom page — `ActivityLogPage` in the spike is a small example — or expose it through your own reporting tools. Use `.meta(..)` on an `ActivityFeed` widget to show recent events on the dashboard; see [Pages & widgets](/guides/pages-and-widgets/).

## Related guides

- [Resources](/guides/resources/) — mutations that emit events.
- [Relations](/guides/relations/) — attach, detach and has-one saves.
- [Pages & widgets](/guides/pages-and-widgets/) — build an activity log page or feed.

For the design rationale see [docs/08-actions-and-policies.md](https://github.com/loco-admin/loco-admin/blob/main/docs/08-actions-and-policies.md).
