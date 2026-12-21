# Motion & Visual Effects Guidelines

## 1. Purpose

This document defines the motion system, visual effects, interaction feedback, and animation guidelines for Loco Admin.

The goal is to create a modern, polished, and responsive administrative interface without sacrificing performance, accessibility, reliability, or usability.

Loco Admin should maintain a visual identity based on **Modern Soft Industrial + Subtle Motion**.

Visual effects must serve a functional purpose. They should improve hierarchy, communicate interaction states, and provide feedback rather than exist purely as decoration.

## 2. Design Philosophy

Follow these principles:

1. **Subtle over excessive:** Prefer restrained effects over visually dominant animations.
2. **Functional motion:** Every animation should communicate a state change or provide interaction feedback.
3. **Performance first:** Prefer CSS transforms and opacity over expensive layout and paint operations.
4. **Consistent behavior:** Similar components must share the same motion characteristics.
5. **Accessible by default:** Respect reduced-motion preferences and maintain keyboard accessibility.
6. **Progressive enhancement:** Core functionality must remain usable when animations are disabled.
7. **Responsive interaction:** Support mouse, keyboard, touch, and other input methods appropriately.

## 3. Background Effects

### 3.1 Subtle Mesh Gradient

**Status: Recommended, limited usage.**

Use a subtle mesh gradient to introduce visual depth into selected interface regions.

Recommended locations:
- Dashboard welcome section.
- Dashboard overview header.
- Empty-state illustrations or presentation areas.
- Selected onboarding sections.

Recommended colors:
- Evergreen: `#167A5B`
- Soft lime: `#D7F36A`
- Background: `#F3F7F4`

Guidelines:
- Keep gradient opacity low.
- Avoid large, highly saturated color transitions.
- Do not apply mesh gradients to every page or card.
- Ensure text contrast remains accessible.
- Prefer static gradients over continuously animated gradients.

### 3.2 Radial Gradient Glow

**Status: Recommended.**

Use a subtle radial gradient to create depth behind selected content.

Recommended locations:
- Dashboard hero sections.
- Welcome panels.
- Selected promotional or onboarding areas.

The glow must remain visually secondary to the actual content.

### 3.3 Dot Grid and Technical Texture

**Status: Recommended, optional.**

A subtle dot-grid or technical grid texture may be used to reinforce Loco Admin's engineering-oriented identity.

Guidelines:
- Use very low opacity.
- Avoid reducing text readability.
- Keep the texture static.
- Do not use it as a default background for data tables or forms.

### 3.4 Glassmorphism

**Status: Restricted usage.**

Glassmorphism may be used for floating interface elements.

Approved locations:
- Dropdown menus.
- Command palette.
- Popovers.
- Modal backdrops or selected overlay surfaces.

Guidelines:
- Use restrained transparency and blur.
- Maintain sufficient contrast.
- Provide a solid background fallback.
- Avoid applying glass effects to primary content surfaces.
- Do not use backdrop filters excessively in large or frequently updated regions.

Glassmorphism must never become the primary visual language of Loco Admin.

## 4. Interaction Effects

### 4.1 Card Hover

Cards may provide subtle feedback when users hover over them.

Recommended behavior:
- Slight elevation.
- Subtle shadow increase.
- Border color emphasis.
- Optional icon color transition.

Recommended transform:

`translateY(-2px)`

Guidelines:
- Only activate hover effects on devices that support hover.
- Avoid large movement.
- Do not make informational cards appear clickable unless they actually are interactive.
- Maintain consistent card dimensions.

### 4.2 Button Hover and Pressed States

Buttons must provide clear interaction feedback.

Recommended behavior:
- Hover: subtle background or border color change.
- Active: slight scale reduction.
- Focus: visible focus ring.
- Disabled: visually distinguishable and non-interactive.
- Loading: communicate that an operation is in progress.

Recommended active transform:

`scale(0.98)`

Avoid excessive bouncing, elastic movement, or dramatic scaling.

### 4.3 Navigation Interaction

Navigation items should provide consistent feedback.

Recommended behavior:
- Hover background highlight.
- Active navigation indicator.
- Smooth color transition.
- Optional subtle icon color transition.

The active state must remain distinguishable without relying exclusively on color.

### 4.4 Table Row Hover

Table rows may use a subtle background highlight to improve readability and indicate pointer position.

Guidelines:
- Do not move table rows during hover.
- Do not alter column dimensions.
- Preserve selected-row states.
- Ensure hover styling does not conflict with status indicators.

### 4.5 Widget Interaction

Dashboard widgets may use:
- Subtle border emphasis.
- Small shadow transitions.
- Icon color changes.
- Clear focus states.

Avoid animated charts or continuously moving elements unless they communicate meaningful live data.

### 4.6 Touch and Pointer Behavior

Hover must never be the only way to discover or activate functionality.

For touch devices:
- Provide visible pressed states.
- Ensure interactive targets are comfortably sized.
- Avoid hover-dependent menus.
- Support explicit click or tap behavior.

Use pointer capability detection where appropriate.

## 5. Loading and Feedback Animations

### 5.1 Skeleton Loading

**Status: High priority.**

Skeleton loading is the preferred loading experience for content-heavy interface regions.

Recommended locations:
- Data tables.
- Dashboard statistics.
- Resource lists.
- Record details.
- Widget content.
- User and role listings.

Guidelines:
- Match skeleton dimensions to the expected content layout.
- Avoid unnecessary layout shifts.
- Use restrained shimmer animation.
- Do not display skeletons for extremely short operations when they would create distracting flicker.
- Provide an appropriate fallback when reduced motion is enabled.

### 5.2 Spinner

**Status: Recommended.**

Use spinners for short, localized operations.

Examples:
- Save button.
- Delete action.
- Refresh action.
- Small asynchronous control.

Do not replace the entire page with a spinner when only one component is loading.

### 5.3 Progress Indicator

**Status: Recommended for long-running operations.**

Use progress indicators for:
- Import and export.
- File uploads.
- Bulk operations.
- Long-running background tasks.

Only display a numerical percentage when actual progress information is available.

If progress cannot be measured, use an indeterminate indicator and communicate the current operation.

### 5.4 Toast Notifications

Toast notifications should communicate operation outcomes.

Recommended transitions:
- Fade in.
- Slight vertical or horizontal movement.
- Fade out.

Use appropriate messages for:
- Success.
- Validation or operation failure.
- Warning.
- Informational feedback.

Guidelines:
- Do not display duplicate notifications after repeated HTMX requests.
- Ensure important messages are accessible to assistive technologies.
- Provide sufficient reading time.
- Do not use color as the only status indicator.

## 6. Motion Tokens

All motion should use centralized timing and easing values.

Suggested baseline:

| Token | Duration | Easing | Usage |
|---|---:|---|---|
| Motion fast | 100ms | ease-out | Button pressed state |
| Motion normal | 150–180ms | ease-out | Hover and color changes |
| Motion dropdown | 160ms | ease-out | Dropdown and popover |
| Motion modal | 200ms | ease-out | Modal transitions |
| Motion notification | 220ms | ease-out | Toast transitions |
| Motion slow | 250ms | ease-in-out | Larger interface transitions |
| Skeleton shimmer | 1.5s | linear | Loading placeholder |

Recommended easing:

`cubic-bezier(.2, .8, .2, 1)`

These values are starting points. Validate them against real interface behavior and avoid introducing inconsistent timing values across components.

## 7. Animation Performance

Prefer animations involving:
- `transform`
- `opacity`
- Color transitions where appropriate

Avoid unnecessary animation of:
- Width and height.
- Top, left, right, and bottom.
- Large box shadows.
- Large backdrop-filter regions.
- Expensive background effects.

Additional requirements:
- Avoid continuous animations on static interface elements.
- Avoid unnecessary JavaScript-driven animation loops.
- Do not animate large data tables during updates.
- Avoid layout shifts during loading and transitions.
- Use `will-change` only when profiling demonstrates a real benefit.
- Do not add animation libraries unless the project has a concrete requirement that CSS cannot reasonably satisfy.

## 8. HTMX Integration

Motion and loading feedback must integrate correctly with the HTMX request lifecycle.

### 8.1 Loading Indicators

Use HTMX loading indicators for server-backed interactions.

The interface must:
- Show loading feedback when a request begins.
- Remove loading feedback when the request completes.
- Avoid leaving controls permanently disabled after failed requests.
- Prevent duplicate submissions when appropriate.

### 8.2 Fragment Replacement

Animations must not interfere with fragment replacement.

Requirements:
- Define appropriate HTMX targets.
- Use deliberate swap strategies.
- Avoid repeatedly appending content when replacement is intended.
- Prevent duplicate notification fragments.
- Avoid initializing the same interaction multiple times.
- Ensure removed elements do not retain unnecessary event listeners or references.

### 8.3 Lifecycle Safety

Any custom animation or JavaScript initialization associated with dynamically replaced content must be lifecycle-safe.

Requirements:
- Initialization must be idempotent.
- Global event listeners must not be registered repeatedly.
- Component-specific state must remain scoped.
- Removed elements must not leave unnecessary retained references.
- Repeated interactions must not cause unbounded DOM growth.

Use HTMX lifecycle events only when required by the implementation.

## 9. Alpine.js Integration

Alpine.js may control local interaction states such as:
- Dropdown visibility.
- Modal visibility.
- Disclosure panels.
- Simple tabs.
- Local toggles.

Guidelines:
- Keep Alpine state local to the component.
- Avoid duplicating server-owned application state.
- Avoid unnecessary watchers and reactive computations.
- Ensure components remain functional after HTMX swaps.
- Do not use Alpine to replace server-side authorization or validation.

Animations should remain primarily CSS-driven.

## 10. Accessibility and Reduced Motion

Respect the user's motion preferences.

Use:

`@media (prefers-reduced-motion: reduce)`

When reduced motion is enabled:
- Disable non-essential animations.
- Remove unnecessary movement and parallax.
- Reduce transition duration.
- Keep loading feedback understandable.
- Preserve all functional state