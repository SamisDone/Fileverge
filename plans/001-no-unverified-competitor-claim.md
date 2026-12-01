# 001 · Replace the unverified claim about other tools

- **Rule:** XP-22b, Only verified claims about competitors (copy, bad-tone, soft). Canon `public-2026.11.06-1`, checksum `2ff9cedd3abd8868acb8ea7c4fffa3b32cd6ed6971788ad3aca4a1a8d19ab78f`. Judgement.
- **Blocking status:** none. Neither `REQUIRES-APPROVAL` nor `TOUCHES-DS`.

## Problem

Both texts say other tools only compare names, sizes and dates. That is not verified, and it is wrong for several of them: FreeFileSync, Beyond Compare and WinMerge can compare by content. The advantage should be stated as Fileverge's own intent.

`site/index.html`, lines 63–68:

```html
<p>
  Most tools compare names, sizes and dates, which can all look right while the contents are wrong. Fileverge
  reads both copies of every file that could be the same, compares their SHA-256 hashes, and only calls a file
  identical when that check succeeded. Everything else gets a status and a reason you can read.
</p>
```

`README.md`, line 39 (one line):

```markdown
File managers and sync tools compare names, sizes and dates, which can all look right while the contents are wrong. Fileverge reads both copies of every file that could be the same and compares their SHA-256 hashes. A file is called identical only when that check succeeded. Everything else gets a status and a reason you can read, and nothing in either location is ever written to.
```

## Target

Only the first sentence changes, in both files, to:

> Names, sizes and dates can all look right while the contents are wrong.

## Steps

1. In `site/index.html`, replace `Most tools compare names, sizes and dates, which can all look right while the contents are wrong.` with `Names, sizes and dates can all look right while the contents are wrong.`
2. In `README.md`, replace `File managers and sync tools compare names, sizes and dates, which can all look right while the contents are wrong.` with `Names, sizes and dates can all look right while the contents are wrong.`
3. Run `pnpm exec prettier --write site/index.html README.md`.

## Scope bounds

Change nothing else in either paragraph or file.

## Verification

- `grep -n "Most tools\|File managers and sync tools" site/index.html README.md` returns nothing.
- `pnpm format:check` passes.
- The rest of each paragraph is unchanged (`git diff` shows one sentence per file).
