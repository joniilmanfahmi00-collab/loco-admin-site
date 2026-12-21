# 08. Actions and Policies

## 8.1 Actions

Actions represent user-triggered operations. Examples:
- View.
- Edit.
- Delete.
- Restore.
- Publish/unpublish.
- Export.
- Custom domain operation.

Actions may be record-level, page-level, or bulk actions.

## 8.2 Authorization model

Authorization must be enforced on the server for every request. Hiding a button is not authorization.

The system should support checks at multiple levels:
- Panel access.
- Resource access.
- Operation access.
- Record access.
- Field visibility/editability where necessary.
- Bulk action access.

Illustrative contract:

```rust
pub trait ResourcePolicy {
    type Principal;

    fn can_view(
        principal: &Self::Principal,
        record: Option<&Self::Model>,
    ) -> bool;
}
```

This is only a conceptual sketch. Real policy design must account for async permission checks, tenant scoping, and the host application's principal type.

## 8.3 Deny by default

If no policy is configured, the framework must follow a documented safe default. Sensitive operations should be denied unless explicitly enabled. The project must decide whether read-only access is permitted by default for authenticated panel users.

## 8.4 Action lifecycle

1. Resolve action identifier from a registered allowlist.
2. Authenticate the principal.
3. Load the target record(s) within the permitted scope.
4. Authorize the operation.
5. Validate action input.
6. Execute through application/domain logic.
7. Record audit information when configured/required.
8. Return a safe response and user notification.

Never trust record IDs or selected IDs merely because they came from a rendered form.

## 8.5 Destructive actions

- Require explicit configuration.
- Use confirmation UI.
- Re-authorize on submission.
- Consider optimistic locking or conflict detection.
- Bulk destructive operations should have stricter limits and audit records.

## 8.6 Audit trail

Audit records may include:
- Actor identifier.
- Action.
- Resource type and record identifier.
- Timestamp.
- Request/correlation ID.
- Relevant changed field names.
- Outcome.

Avoid recording passwords, tokens, secrets, or full sensitive payloads. Define retention, access, and deletion policies at application level.

## 8.7 Acceptance criteria

- Every action is authorized server-side.
- Record scoping is applied before mutation.
- Bulk actions enforce selection limits.
- Destructive actions require explicit configuration and confirmation.
- Audit logging avoids sensitive values.
- Authorization failures do not leak record existence when concealment is configured.
