# Responsive Behavior

## General approach
Use a content-first layout. Breakpoints should respond to the content's needs, not imitate arbitrary device categories. Follow the breakpoint conventions already present in the repository.

## Wide desktop
- Keep navigation, page title, primary action, and content hierarchy stable.
- Use available width for useful data density, not oversized empty gutters.
- Tables may show the full set of important columns.

## Tablet / compact desktop
- Reduce secondary spacing before reducing text legibility.
- Allow toolbars to wrap in a deliberate order.
- Keep primary actions easy to find.
- Consider hiding low-priority table columns only when the information remains accessible elsewhere.

## Mobile / narrow viewport
- Navigation becomes a usable compact pattern.
- Stack page title and actions when horizontal space is insufficient.
- Forms use a single-column layout unless a paired field remains clearly usable.
- Tables use a deliberate overflow or alternate presentation strategy.
- Dialogs should fit the viewport and remain scrollable without trapping the page.
- Tap targets should be comfortably usable.

## Verification widths
At minimum, inspect:
- 1440px wide desktop
- 1024px compact desktop/tablet landscape
- 768px tablet
- 390px narrow mobile

Use actual browser screenshots at consistent viewport dimensions when comparing against design exports. Do not claim responsive QA based only on reading CSS.
