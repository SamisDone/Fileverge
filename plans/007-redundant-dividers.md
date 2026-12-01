# 007 · Remove two dividers that spacing already provides

- **Rule:** DEC-2, Lines only where structure needs them (interface, hard). Canon `public-2026.11.06-1`, checksum `2ff9cedd…19ab78f`. Judgement.
- **Blocking status:** none.

## Problem

Two lines in `site/style.css` mark edges that spacing already marks.

1. Between the two Linux downloads, lines 317–321. There is already 52px of space, and each block starts with its own bold link:

   ```css
   .file + .file {
     margin-top: 28px;
     padding-top: 24px;
     border-top: 1px solid var(--line);
   }
   ```

2. Above the footer, lines 441–447. There is already 96px of space above it:

   ```css
   .foot {
     margin-top: 96px;
     padding: 28px 0 40px;
     border-top: 1px solid var(--line);
     font-size: 14px;
     color: var(--muted);
   }
   ```

Checked and kept, because they are exceptions under DEC-2:

- The borders of the FAQ rows: each row is a control (a disclosure).
- The border of the code blocks: in the light theme, `#ffffff` on `#f4f5f6` is too faint to mark the edge without it.
- The outline of the screenshots: they share the page's background colour (KR-9).

## Target

1. `.file + .file { margin-top: 40px; }`, with `padding-top` and `border-top` removed. The 40px is close to the 52px it had, without the line.
2. `.foot { margin-top: 96px; padding: 28px 0 40px; font-size: 14px; color: var(--muted); }`, with `border-top` removed.

## Steps

1. Replace the `.file + .file` rule with `.file + .file { margin-top: 40px; }`.
2. Delete the line `border-top: 1px solid var(--line);` from `.foot`.
3. Run `pnpm exec prettier --write site/style.css`.

## Scope bounds

Keep the FAQ, code-block and screenshot lines.

## Verification

- At 1280px and 390px wide, in both themes, the two Linux downloads still read as two separate items, and the footer still reads as separate from the FAQ.
