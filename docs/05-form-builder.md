# 05. Form Builder

## 5.1 Purpose

The Form Builder defines input fields, layout, validation, defaults, and submission behavior for create/edit workflows and custom Pages.

## 5.2 Field model

Initial field candidates:
- Text.
- Textarea.
- Email.
- Number.
- Password.
- Checkbox.
- Select.
- Radio.
- Date and datetime.
- Hidden, only when explicitly justified.
- File upload, after security and storage contracts are defined.

Each field should support applicable options:
- Label and help text.
- Required/optional.
- Default value.
- Read-only/disabled.
- Length/range constraints.
- Server-side validation.
- Conditional visibility, if supported safely.
- Accessible error rendering.

## 5.3 Validation

Server-side validation is authoritative. Client-side validation is a usability enhancement only.

Validation errors should:
- Be associated with the relevant field.
- Preserve safe user input after validation failure.
- Avoid echoing secrets such as passwords.
- Be rendered accessibly.
- Use consistent error structures.

## 5.4 Submission lifecycle

1. Authorize the operation.
2. Parse request data.
3. Validate CSRF token where applicable.
4. Deserialize and validate input.
5. Run domain/application validation.
6. Execute the operation, preferably transactionally where required.
7. Return success redirect or HTMX fragment response.
8. Render validation or conflict errors without losing safe input.

## 5.5 Mass assignment

Do not deserialize arbitrary request bodies directly into a database ActiveModel. Map explicitly declared form fields to allowed model attributes or application command types.

## 5.6 File uploads

File upload support should not ship until the project defines:
- Size limits.
- Allowed content types and file signatures.
- Filename normalization.
- Storage backend contract.
- Authorization for upload and download.
- Malware scanning integration strategy, if needed.
- Cleanup of abandoned temporary uploads.
- Safe serving headers and download behavior.

## 5.7 Acceptance criteria

- Every declared field renders with an accessible label.
- Server-side validation is mandatory.
- Unknown submitted fields are rejected or ignored according to a documented strict policy.
- Sensitive values are not echoed back.
- Create/edit mapping is explicit.
- File uploads are disabled until the upload security contract is implemented.
