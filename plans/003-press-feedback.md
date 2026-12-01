# 003 · Press feedback on the website's buttons

- **Rule:** KR-10, Press feedback scales to exactly 0.96 (interface, hard), with KR-16, Duration follows the weight of the action. Canon `public-2026.11.06-1`, checksum `2ff9cedd…19ab78f`. Judgement.
- **Blocking status:** none.

## Problem

`site/style.css` gives `.button` (lines 203–213) and `.copy` (lines 351–362) no `:active` state, so pressing them gives no feedback.

```css
.button {
  display: inline-flex;
  ...
  line-height: 1.3;
}
```

## Target

Add after the `.button.primary:hover` rule (ends at line 220):

```css
/* Pressing a button gives direct feedback: a short scale, interruptible because it is a transition. */
.button,
.copy {
  transition: transform 120ms ease-out;
}
.button:active,
.copy:active {
  transform: scale(0.96);
}
@media (prefers-reduced-motion: reduce) {
  .button,
  .copy {
    transition: none;
  }
}
```

## Repo conventions

The app also respects reduced motion (`src/styles.css`, the `@media (prefers-reduced-motion: reduce)` block at the end).

## Steps

1. Insert the target CSS directly after the `.button.primary:hover { … }` rule in `site/style.css`.
2. Run `pnpm exec prettier --write site/style.css`.

## Scope bounds

Do not change colours, sizes or any other rule.

## Verification

- `grep -n "scale(0.96)" site/style.css` finds one line.
- Serve the site (`python -m http.server -d site`), press and hold each kind of button: the download buttons and a Copy button shrink slightly and return on release. With reduced motion on, they shrink without animating.
