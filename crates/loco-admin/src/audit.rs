//! Audit hooks for administration actions.
//!
//! An [`Audit`] implementation observes mutations performed through a panel.
//! The default [`NoopAudit`] records nothing; applications can plug a
//! database-backed or logging implementation. Audit failures must never fail
//! the request - implementations log their own errors
//! (`docs/08-actions-and-policies.md` §8.6).

use async_trait::async_trait;
use loco_rs::prelude::*;
use serde::Serialize;

/// A mutating action worth an audit record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    /// A record was created.
    Create,
    /// A record was updated.
    Update,
    /// A record was deleted.
    Delete,
}

impl AuditAction {
    /// Stable machine-readable name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Update => "update",
            Self::Delete => "delete",
        }
    }
}

/// How the audited action ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    /// The action completed.
    Success,
    /// The action was attempted but failed.
    Failure,
}

impl AuditOutcome {
    /// Stable machine-readable name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
        }
    }
}

/// One audit record.
///
/// Deliberately excludes submitted values: field names and identifiers are
/// enough to trace an action without persisting secrets
/// (`docs/08-actions-and-policies.md` §8.6).
#[derive(Debug, Clone, Serialize)]
pub struct AuditEvent {
    /// Principal that performed the action.
    pub actor_pid: String,
    /// What was done.
    pub action: AuditAction,
    /// Resource slug.
    pub resource: String,
    /// Primary-key string of the affected record, when known.
    pub record_id: Option<String>,
    /// Result of the action.
    pub outcome: AuditOutcome,
}

/// Receives audit events for a panel.
#[async_trait]
pub trait Audit: Send + Sync {
    /// Record `event`. Failures are logged by the implementation, never
    /// propagated to the request.
    async fn record(&self, db: &DatabaseConnection, event: &AuditEvent);
}

/// Audit implementation that records nothing.
pub struct NoopAudit;

#[async_trait]
impl Audit for NoopAudit {
    async fn record(&self, _db: &DatabaseConnection, _event: &AuditEvent) {}
}
