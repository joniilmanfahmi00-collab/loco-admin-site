# Accessibility Checklist

Use this as an acceptance checklist for every meaningful UI change.

## Structure
- [ ] One clear page-level heading.
- [ ] Semantic landmarks and heading order.
- [ ] Buttons perform actions; links navigate.
- [ ] Tables use proper header cells and associations.

## Keyboard
- [ ] All controls are reachable by keyboard.
- [ ] Focus order follows the visual and task order.
- [ ] Focus indicator is visible.
- [ ] Menus and dialogs support expected keyboard behavior.
- [ ] No keyboard traps.

## Forms
- [ ] Every input has a programmatic label.
- [ ] Help text and errors are associated with the control.
- [ ] Required fields are identified.
- [ ] Validation does not rely on color alone.
- [ ] Focus or an error summary guides users to invalid fields where appropriate.

## Dynamic updates
- [ ] Important HTMX updates are announced when appropriate.
- [ ] Loading and success/failure states are perceivable.
- [ ] Focus is not unexpectedly lost after swaps.
- [ ] Dialog focus is managed and restored appropriately.

## Visual
- [ ] Text and controls have sufficient contrast.
- [ ] Status is not communicated by color alone.
- [ ] Content remains usable at zoom and narrow viewport sizes.
- [ ] Motion is restrained and does not obscure content.
