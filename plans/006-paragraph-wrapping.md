# 006 · No orphaned words at the end of paragraphs

- **Rule:** KR-7, Line breaks follow the sentence (interface, hard): "Content paragraphs use text-wrap: pretty". Canon `public-2026.11.06-1`, checksum `2ff9cedd…19ab78f`. Judgement.
- **Blocking status:** none.

## Problem

`site/style.css` lines 100–102 style paragraphs without `text-wrap: pretty`, so a paragraph can end with a single word on its last line:

```css
p {
  margin: 0 0 16px;
}
```

## Target

```css
p {
  margin: 0 0 16px;
  text-wrap: pretty;
}
```

## Steps

1. Add `text-wrap: pretty;` to the `p { … }` rule.
2. Run `pnpm exec prettier --write site/style.css`.

## Scope bounds

Do not add `text-wrap: balance` to the headings. They are short and fit on one line.

## Verification

- `grep -n "text-wrap: pretty" site/style.css` finds one line.
- At 1280px and 390px wide, no paragraph in "The problem", "How it works" or "Install" ends with a single word.
