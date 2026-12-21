# Component Specifications

These specifications describe expected behavior. Inspect existing code before creating new components; extend a shared component when that is safer than introducing a parallel implementation.

## Application shell
- Persistent primary navigation with a clear active destination.
- Main content region with a predictable maximum-width strategy where appropriate.
- Header actions should not compete with the page title.
- On narrow screens, navigation must collapse into an accessible menu or another documented compact pattern.
- Avoid nested scroll containers unless the use case requires them.

## Buttons
Variants:
- Primary: the main action in a page or form.
- Secondary: useful alternative action.
- Tertiary/ghost: low-emphasis action.
- Destructive: actions that delete or irreversibly change data.

Requirements:
- Use native `<button>` for actions and `<a>` for navigation.
- Include visible focus and disabled states.
- Prevent accidental double submission where a mutation is in progress.
- Loading state must communicate progress without shifting the layout unnecessarily.

## Form controls
- Label, control, hint, and error should have a consistent relationship.
- Required and optional fields must be communicated clearly.
- Server-side validation is authoritative.
- Preserve submitted values after validation failure when safe.
- Use correct input types and autocomplete attributes.
- Avoid placeholder-only labels.

## Data table
- Use semantic table markup for tabular data.
- Keep headings visible and unambiguous.
- Align numeric values consistently.
- Provide server-side pagination for large datasets.
- Filters and sorting must be reflected in a predictable URL or server state where appropriate.
- Empty state should explain why there is no data and provide a relevant next action when possible.
- On small screens, choose a deliberate strategy: horizontal scrolling, reduced columns, or a card representation. Do not let columns collapse into unreadable fragments.

## Status indicator
- Combine color with text or an accessible label.
- Keep status vocabulary consistent.
- Do not use the lime accent as the only signal for success or warning.

## Dialog and popover
- Use for focused, bounded tasks only.
- Support keyboard access, Escape behavior where appropriate, and focus management.
- Avoid placing long multi-step workflows in tiny dialogs.
- For server-backed dialog content, define the HTMX target and cleanup behavior explicitly.

## Flash message / notification
- Announce important server outcomes accessibly.
- Do not rely only on transient color.
- Keep messages concise and actionable.
- Avoid stacking duplicate messages after repeated HTMX swaps.

## Resource relationship control
- Make relationship type and cardinality understandable.
- Clearly distinguish selection, creation, and navigation to related records.
- Handle empty, loading, invalid, and permission-denied states.
- Do not fetch or render every related record without pagination or a clear bounded limit.
