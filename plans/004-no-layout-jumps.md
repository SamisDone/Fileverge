# 004 · Stop the Copy button and the hero line from moving the layout

- **Rule:** ST-4, No layout jumps on state change (interface, hard). Canon `public-2026.11.06-1`, checksum `2ff9cedd…19ab78f`. Judgement.
- **Blocking status:** none.

## Problem

1. **Copy button width.** `site/main.js` line 133 changes the label from `Copy` to `Copied` and back, so the button widens and narrows. `.copy` (`site/style.css` lines 351–362) has no minimum width.
2. **Hero line on narrow screens.** `site/index.html` line 40 has `<p class="cta-meta" id="hero-meta" hidden></p>`. `main.js` fills it in when the GitHub release arrives. Below 760px the download button is full width (`.cta .button { width: 100%; }`), so this line wraps under the button and pushes the "All downloads and checksums" link and the screenshot down after the page has loaded. On wider screens it sits beside the button and moves nothing.

## Target

1. Give the Copy button the width of its longer label, in `site/style.css` inside `.copy { … }`:

   ```css
   min-width: 5.5em;
   ```

2. Reserve the line's height on narrow screens. Inside the existing `@media (max-width: 760px) { … }` block in `site/style.css`, add:

   ```css
   .cta {
     min-height: calc(44px + 12px + 1.6em);
   }
   ```

   44px is the button's minimum height, 12px the `.cta` row gap, and 1.6em one line of the meta text (line-height 1.6).

## Execution note (2026-12-01)

Measured in headless Edge at 390px, the target in step 2 moved the jump instead of removing it. `.cta` wraps, so with a `min-height` its one flex line stretched and the button sat 18px lower until the version line appeared. The executed rule adds `align-content: flex-start` and reserves `1.6 * var(--text-sm)`, the meta text's own line height, instead of `1.6em`, which was 3px too tall. Result at 390px: the button stays at 404.4px and the link at 494.8px before and after the line appears, and the Copy button stays 77px wide in both states (it was 54px, then 66px).

## Steps

1. Add `min-width: 5.5em;` as the last declaration of `.copy { … }`.
2. Add the `.cta` rule above as the last rule inside `@media (max-width: 760px)`.
3. Run `pnpm exec prettier --write site/style.css`.

## Scope bounds

Do not change `main.js` or the HTML. Do not reserve space on wide screens.

## Verification

- At 390px wide, load the page with the network throttled. The screenshot below the button doesn't move when "Version … · … MB" appears.
- Click Copy: the button keeps its width while it reads "Copied".
- Check both themes.
