# ADR 0030: Panel-level access policy, deny by default

- **Status:** Accepted
- **Date:** 2026-12-21
- **Source:** `crates/loco-admin/src/auth.rs`, `src/panel.rs`, spike `tests/requests/admin_access.rs`

## Context

`PanelAuth` only validated the host JWT, and `AllowAuthenticated` was the
default resource policy: any valid host token (for example from the
application's normal login API) reached the panel, and the dashboard had
no policy check at all. Authentication alone was treated as
authorization.

## Decision

- A new host-supplied policy decides panel access:

  ```rust
  #[async_trait]
  pub trait PanelAccess: Send + Sync {
      async fn can_access(&self, db: &DatabaseConnection, principal: &UserClaims) -> bool;
  }
  ```

  It is installed with `Panel::access(..)` (like `.authenticator(..)`)
  and may query the database (role lookups are expected).
- **Deny by default**: when no policy is installed, every authenticated
  principal is denied. `AllowAllPanelAccess` is the explicit opt-in to
  the old behaviour for hosts that rely on the JWT alone (documented as
  insecure for production).
- Enforcement happens once in `PanelAuth::from_request_parts`, after JWT
  validation, so every panel route is covered: dashboard, resources,
  pages, uploads, relations and export. Denied principals get **403**;
  anonymous behaviour is unchanged (redirect to login, 401 for HTMX).
  Resource and page policies still apply on top.
- **Roles are read from the database on every request, never from JWT
  claims.** The spike's `AdminRoleAccess` looks the user up by `pid` and
  compares the stored `role`; changing a role takes effect on the next
  request without issuing a new token.
- Role defaults in the spike: accounts created without an explicit role
  (browser signup, fixtures) get `member` from the users model's
  `before_save`; the `user:create` terminal task writes `admin` directly
  to the database. This makes the two creation paths visibly different.

## Consequences

- **Breaking change** for hosts: a panel without `.access(..)` denies all
  principals after this release. Migration is one line per panel
  (`AllowAllPanelAccess` for the old behaviour, or a real policy).
- `PanelAuth` now fails closed outside a mounted panel too (no policy
  extension means 403), which is the safe default for an auth surface.
- Logging in as a member succeeds but the panel answers 403; a friendlier
  login message is a possible follow-up, not part of this fix.
- Because roles are editable from the panel, the spike's users model guards
  the last administrator: demotion is refused in `before_save`, deletion in
  `before_delete` (single and bulk delete both go through
  `Model::delete`, which runs the hook). The check is not race-free - two
  admins demoting each other concurrently can still pass it; production
  should run it in a transaction with a row lock.
- The audit log records that a record changed, not the role's old and new
  values. Capturing before/after values needs an `AuditEvent` extension and
  is a documented follow-up.
