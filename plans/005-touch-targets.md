# 005 · Touch-sized targets for the Copy buttons and standalone links

- **Rules:** KR-3, Touch targets on touch screens (interface, hard). Detector J-5, small text (`site/style.css` line 356, `.copy { font-size: 13px }`, severity orange). Canon `public-2026.11.06-1`, checksum `2ff9cedd…19ab78f`. KR-3 is judgement; J-5 is from the unslop detector.
- **Blocking status:** none.

## Problem

On a phone:

- The Copy buttons are 28px tall (`min-height: 28px`) with 13px text.
- The standalone links "All downloads and checksums" (`.cta-other a`, 14px text) and "Debian package (.deb)" (`.link-strong`) are only as tall as their line of text.

All of these are well under 44×44px. The links inside running text, for example "Release notes", stay as they are.

## Target

Append to `site/style.css`, after the `@media (max-width: 760px)` block:

```css
/* On touch screens, every standalone control is at least 44px tall. */
@media (pointer: coarse) {
  .copy {
    min-height: 44px;
    padding: 6px 14px;
    font-size: 14px;
  }
  .cta-other a,
  .link-strong {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }
}
```

## Execution note (2026-12-01)

Plan 008 already set the Copy text to `var(--text-sm)` (14px), which resolves J-5, so the `font-size: 14px` line was left out rather than adding a literal size back. Measured in headless Edge at 390px: with a coarse pointer the Copy button, "All downloads and checksums" and "Debian package (.deb)" are 44px tall; with a fine pointer they stay 28, 19 and 21px.

## Steps

1. Append the target block at the end of `site/style.css`.
2. Run `pnpm exec prettier --write site/style.css`.

## Scope bounds

Desktop sizes stay the same: the block applies only to coarse pointers. Don't change links inside paragraphs.

## Verification

- In the browser's device emulation with touch (for example 390×844), each Copy button and the two links measure at least 44px tall in the element inspector.
- On desktop, nothing changes (compare with a screenshot from before).
- Check both themes.
