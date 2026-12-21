# Security Policy

Loco Admin is an administration surface: we treat security reports as
high priority and prefer secure defaults over convenient ones.

## Supported versions

The project is pre-1.0 and ships from the `main` branch. Security fixes are
applied to the latest published version of the `loco-admin` crate; older
versions are not maintained separately.

| Version | Supported |
|---|---|
| latest 0.x release | yes |
| older 0.x releases | no |

## Reporting a vulnerability

**Do not open a public issue for a security problem.**

Use GitHub's private vulnerability reporting on this repository:
*Security* tab -> *Report a vulnerability*. This opens a private advisory
visible only to the maintainers.

Please include:

- affected version/commit and the component (panel, resource, form field,
  upload, rich text sanitizer, ...);
- reproduction steps or a proof-of-concept request;
- the impact you observed (what an attacker can read, change, or execute);
- any suggested fix or mitigation.

You can expect an acknowledgement as soon as possible and an assessment
with a remediation plan for confirmed reports. Fixes are released with a
GitHub security advisory that credits the reporter unless anonymity is
requested.

## Scope

In scope, among others:

- panel authentication/authorization bypasses, broken object-level access,
  cross-tenant access;
- XSS through rendered content (including rich text and stored values);
- SQL injection through filters, sorting or identifiers;
- unsafe file upload handling (type/signature checks, path traversal,
  unauthorized download);
- CSRF, open redirects, mass assignment;
- leaking secrets, tokens or internal paths in responses or logs.

Out of scope:

- issues in dependencies that are already publicly known (please report
  them upstream, and tell us if Loco Admin needs a version bump);
- findings that require an already-compromised administrator account or
  physical access;
- missing hardening headers the host application is expected to configure
  (documented compatibility notes live in `docs/`).

## Disclosure

We coordinate disclosure with the reporter and prefer a fixed release
before details are published. Please give us reasonable time to ship a
fix before going public.
