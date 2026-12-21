# Design Principles

## Product character
Loco Admin should feel like a capable operations console: composed, legible, efficient, and trustworthy. The interface should help administrators understand the state of their system and complete tasks without visual noise.

## Principles
1. **Clarity before decoration.** Use hierarchy, spacing, typography, and alignment to explain the interface.
2. **Consistent patterns.** Similar actions should look and behave the same across resources.
3. **Dense, not cramped.** Admin interfaces need useful information density, but controls must remain readable and easy to target.
4. **Feedback is part of the feature.** Every meaningful action needs a visible outcome, including failure.
5. **Progressive enhancement.** Core navigation and forms should remain understandable without relying on elaborate client-side behavior.
6. **Quiet confidence.** Use the evergreen identity as an anchor. Reserve lime for emphasis, not large decorative surfaces.
7. **Operational safety.** Destructive and permission-sensitive actions must be explicit.

## Visual hierarchy
- Page title: identifies the current destination.
- Supporting description or breadcrumb: gives context where needed.
- Primary action: one clear dominant action per page region.
- Filters and search: visually secondary to the page title and primary action.
- Data: aligned, scannable, and supported by clear column labels.
- Status: use concise text plus a restrained visual indicator.

## Motion and effects
Use motion only when it clarifies a state transition. Prefer short, subtle transitions. Avoid animated backgrounds, excessive blur, large parallax effects, and glassmorphism that reduces contrast or complicates rendering.

## Iconography
Use one consistent outline icon family throughout the product. Icons should reinforce labels, not replace labels for unfamiliar actions. Keep stroke weight and optical size consistent. Use icons sparingly in dense tables.
