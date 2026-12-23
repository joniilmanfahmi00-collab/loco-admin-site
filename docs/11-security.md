# 11. Security

## 11.1 Security posture

Loco Admin is an administration surface and should be treated as security-sensitive. Secure defaults are more important than minimizing configuration.

## 11.2 Threat areas

- Unauthorized panel access.
- Broken object-level authorization.
- Mass assignment.
- CSRF.
- XSS and unsafe HTML rendering.
- SQL injection through dynamic filters/sorting.
- Session fixation or weak session handling.
- Unsafe file uploads.
- Open redirects.
- Brute-force or abusive requests.
- Sensitive information in logs, errors, exports, or HTML.
- Tenant boundary violations.

## 11.3 Required controls

### Authentication
Integrate with the host Loco application's authentication/session model. Do not invent a parallel identity system by default.

### Authorization
Enforce panel, resource, operation, record, and bulk-action permissions on the server.

### CSRF
For cookie-authenticated state-changing requests, use the host application's supported CSRF mechanism or a documented compatible strategy. HTMX does not remove CSRF risk. The panel itself applies a same-origin guard (`Sec-Fetch-Site`, then `Origin` vs `Host`) to every state-changing route - dashboard, resources, pages, login and logout - independent of the host's middleware; auth cookies are `Secure` by default. See ADR 0031.

### Output encoding
Escape untrusted text by default. Any deliberate raw HTML API must be explicit, narrowly scoped, and documented as unsafe.

### Input handling
Use typed parsing and validation. Allowlist sort keys, filters, actions, and route identifiers. Do not interpolate raw input into SQL.

### Mass assignment
Map declared form fields to allowed attributes or application commands. Never trust arbitrary submitted model fields.

### File uploads
Keep disabled until size, type, storage, authorization, and cleanup policies are implemented.

### Error responses
Do not expose secrets, SQL, stack traces, or internal filesystem paths in production.

### Rate limiting
Protect login and sensitive/high-cost operations. Integrate with application-level controls where possible.

## 11.4 Security headers

Document compatibility with host-app security headers, including content security policy, frame restrictions, MIME sniffing protection, and referrer policy. Do not silently weaken the host application's policy to make a widget work.

## 11.5 Multi-tenancy

If the host application is multi-tenant, tenant scoping must be applied before record access and mutation. A UI filter is not a security boundary.

## 11.6 Security testing

Include tests for:
- Unauthorized access to each operation.
- Cross-tenant record access.
- Forged record IDs.
- CSRF failures.
- XSS payload rendering.
- Invalid sort/filter keys.
- Mass assignment attempts.
- Bulk action limits.
- Upload validation once uploads are supported.
