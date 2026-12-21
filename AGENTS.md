# Loco Admin — Repository Instructions

## Product intent
Loco Admin is an admin-panel framework built on Loco.rs and SeaORM. Its UI is server-rendered HTML with HTMX for server interactions, Alpine.js for small local interactions, and Tailwind CSS for styling. It is not a SPA.

The product should feel dependable, calm, efficient, and coherent. Optimize for operational clarity, predictable behavior, accessibility, and maintainability rather than visual novelty.

## Sources of truth
Use these sources in this order:
1. Existing repository architecture, tests, and established conventions.
2. `docs/design/` specifications and approved screen exports.
3. Existing components and patterns in the codebase.
4. These instructions and the relevant skill files.
5. Your own design judgment only where the sources above are silent.

Do not invent design tokens, component APIs, or product behavior when the repository or design docs already define them. If sources conflict, identify the conflict and ask before making a broad architectural change.

## Visual direction
The current approved visual direction is:
- Evergreen: `#167A5B`
- Soft lime accent: `#D7F36A`
- App background: `#F3F7F4`
- Surface: `#FFFFFF`
- Primary text: `#172622`
- Muted text: `#63766B`
- Border: `#DEE6DE`
- Typography direction: IBM Plex Sans
- Mostly restrained 8–12px corner radii
- Subtle borders and restrained shadows; avoid excessive glassmorphism, gradients, blur, and ornamental animation.

Treat these as documented design references, not proof that native Figma variables or a component library already exist. Before introducing tokens, inspect the repository's actual styling setup and consolidate values into its existing token mechanism.

## Architecture rules
- Keep page rendering on the server. Do not introduce a client-side SPA framework.
- Use HTMX for requests that need server data or server-rendered fragments.
- Use Alpine.js only for local, ephemeral interactions such as dropdown visibility, tabs that do not require server data, disclosure state, and lightweight dialog behavior.
- Prefer semantic HTML and progressive enhancement.
- Keep authorization and validation on the server. Hiding a control is not authorization.
- Keep database access and business rules out of templates.
- Follow the repository's Loco.rs and SeaORM conventions. Do not invent APIs; inspect the installed versions and existing code first.
- Make HTMX targets and swap strategies explicit. Avoid broad `innerHTML` replacement when a narrower target is appropriate.
- Prevent duplicate event handlers and stale client-side state after swaps. Prefer lifecycle-safe initialization and idempotent behavior.
- Do not add polling, SSE, WebSockets, background tasks, or extra infrastructure without a concrete requirement.

## Reliability and performance
- Keep response payloads and rendered fragments appropriately small.
- Paginate large collections on the server. Do not render unbounded tables.
- Avoid N+1 queries; inspect query shape and relationship loading.
- Preserve useful state after validation errors and failed requests.
- Provide loading, empty, success, validation-error, permission-denied, and server-error states where applicable.
- Avoid unbounded DOM growth. Repeated interactions must not continually append duplicate fragments or handlers.
- Use database transactions for multi-step mutations where consistency requires them.
- Never log secrets, session tokens, passwords, or sensitive form values.

## Accessibility and UX
- Every form control needs a programmatic label.
- Preserve keyboard operation, visible focus, sensible tab order, and appropriate dialog behavior.
- Use buttons for actions and links for navigation.
- Communicate destructive actions and provide confirmation when the action is difficult to reverse.
- Do not rely on color alone to communicate status.
- Tables need clear headings and meaningful empty states.
- Keep error messages close to the relevant control and provide a useful summary for long forms.

## Implementation workflow
1. Inspect the relevant code, tests, dependencies, and design docs before editing.
2. State a concise implementation plan for non-trivial changes.
3. Identify the smallest coherent change that satisfies the requirement.
4. Implement the server behavior, markup, HTMX behavior, and local interactions in their proper layers.
5. Add or update tests for behavior and edge cases.
6. Run formatting, linting, tests, and relevant build checks available in the repository.
7. Review the result at desktop and narrow viewport sizes when UI is affected.
8. Report files changed, checks run, known limitations, and any follow-up work.

Do not commit, push, publish, deploy, or perform destructive actions unless the user explicitly approves.

## Before declaring work complete
- Verify the behavior, not just the appearance.
- Check the empty, loading, success, invalid, and failure states relevant to the change.
- Check keyboard access and responsive layout.
- Confirm that HTMX swaps do not create duplicate DOM, listeners, or Alpine state.
- Report any checks that could not be run. Never claim a test or visual review happened if it did not.
