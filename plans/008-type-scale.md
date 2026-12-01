# 008 · Settle the website's type scale

- **Rule:** detector J-10, distinct literal font sizes (`site/style.css` line 57, "16 distinct literal font-size values in this file", severity orange). Canon `public-2026.11.06-1`, checksum `2ff9cedd…19ab78f`; unslop detector.
- **Blocking status:**
  - `REQUIRES-APPROVAL`: which sizes the scale keeps is a design choice for the owner.
  - `TOUCHES-DS`: the change belongs in the site's token block (`:root` in `site/style.css`).

## Decision

Route B. The owner delegated the choice ("do what's best") on 2026-12-01. The scale is 14, 16, 18, 20, 24, 28 and 40px: 24px is kept for the platform headings so they stay between the section headings (28px) and the step headings (20px). On phones, h1 is 28px, the tagline 20px and h2 24px, and the lead text keeps 18px.

## Options that were considered

`site/style.css` sets these sizes directly: 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28, 34 and 40px, plus 0.8em, 0.875em and 1em. There are two legitimate routes.

- **A. Tokenise as they are.** Add `--text-*` custom properties for today's values and use them everywhere. Nothing changes on screen. It gives one place to edit, but the sizes stay as scattered as before.
- **B. Reduce the scale.** Keep 14, 16, 18, 20, 28 and 40px on desktop. Map 13→14, 15→16, 17→18, 22→20, 24→28 and 26→28; on phones, heading sizes step down within the same scale. Fewer sizes, a calmer page, small visible changes.

The tradeoff is that A changes nothing visible but fixes little, while B changes how a few labels and headings look. The owner chooses; this plan doesn't execute until then.

## Steps (after the decision)

1. In `:root`, add `--text-sm`, `--text-base`, `--text-lg`, `--text-xl`, `--text-2xl` and `--text-3xl`. Use today's values for route A, or `14px 16px 18px 20px 28px 40px` for route B.
2. Replace every literal `font-size` in `site/style.css` with `var(--text-…)`, using the mapping for the chosen route. Keep the `em` values on `code`, `kbd` and `pre`; they are relative on purpose.
3. Run `pnpm exec prettier --write site/style.css`.

## Scope bounds

`site/style.css` only. The app's own scale (Tailwind, `src/styles.css`) is out of scope.

## Verification

- Re-run the detector: `node <unslop skill>/scripts/detect.mjs site --json` no longer reports J-10.
- Take full-page screenshots at 1280px and 390px in both themes, before and after. For route A they are identical. For route B, review the differences with the owner.
