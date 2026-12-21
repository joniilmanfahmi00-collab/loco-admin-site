---
name: ui-quality-review
description: Perform evidence-based UI quality reviews for Loco Admin covering visual fidelity, usability, accessibility, responsive behavior, HTMX lifecycle, and reliability.
---

# UI Quality Review

## Use this skill when
Reviewing a UI implementation, completing a screen, assessing a pull request, or checking whether a design is ready for release.

## Review posture
Be specific and evidence-based. Separate:
- confirmed defects
- likely risks
- subjective polish suggestions
- items that could not be verified

Do not praise generically. Do not claim tests, browser checks, or screenshot comparisons that were not actually performed.

## Review dimensions

### 1. Visual fidelity
- Does the page preserve the approved hierarchy?
- Are spacing, alignment, typography, colors, and surface treatments consistent?
- Are primary actions obvious without overpowering the page?
- Are icons consistent and appropriately restrained?
- Are there unintended shifts, clipping, overflow, or inconsistent component sizes?

### 2. Functional UX
- Does every visible control work?
- Are loading, empty, success, validation, permission, and failure states covered?
- Is the next step clear after an error?
- Are destructive actions explicit and safely guarded?
- Is user input preserved after recoverable failures?

### 3. Accessibility
- Semantic landmarks and headings.
- Labels and descriptions for form controls.
- Keyboard access and visible focus.
- Dialog and menu focus behavior.
- Status and errors not conveyed by color alone.
- Dynamic updates announced where appropriate.

### 4. Responsive behavior
Inspect at 1440, 1024, 768, and 390 CSS pixels where browser tooling is available.
Check navigation, page actions, forms, tables, dialogs, overflow, and tap target usability.

### 5. HTMX and Alpine reliability
- Correct target and swap strategy.
- No duplicate fragment accumulation.
- No repeated global listener registration.
- No stale state after swaps.
- No unbounded DOM growth after repeated interactions.
- Server remains authoritative for persisted state and authorization.

### 6. Performance and data behavior
- Server-side pagination for large datasets.
- No obvious N+1 query patterns.
- No unnecessary requests or polling.
- Response size is appropriate for the interaction.
- No sensitive data in client-visible markup or logs.

## Severity
- **Blocker:** security, data integrity, inaccessible critical flow, or major failure.
- **High:** core workflow broken, serious visual or responsive defect, repeated-use leak/duplication.
- **Medium:** meaningful usability inconsistency or missing non-critical state.
- **Low:** minor polish or cosmetic inconsistency.

## Review output
Provide:
1. Overall result: pass, pass with issues, or needs changes.
2. Findings ordered by severity.
3. Evidence: file/line, reproducible steps, screenshot, or test result.
4. Suggested fix.
5. Checks actually run.
6. Unverified areas and limitations.

Do not silently fix code during a review-only task. Ask before broad refactors.
