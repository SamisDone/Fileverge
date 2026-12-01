# 002 · Give the website's performance claim its source

- **Rule:** DEC-5, No fabricated proof (copy, bad-tone, soft). Canon `public-2026.11.06-1`, checksum `2ff9cedd…19ab78f`. Judgement.
- **Blocking status:** none.

## Problem

The numbers are real: they were measured with `crates/engine/examples/stress.rs` and are recorded in `docs/testing.md`. The README links to that record; the website does not, so on the site the claim has no source.

`site/index.html`, lines 189–193:

```html
<li>
  <strong>Built for large folders.</strong> In our test, 100,000 files (5 GB) were compared in about 4 seconds
  on a laptop SSD with the files already cached, using 208 MB of memory. Cancelling stops at once.
</li>
```

## Target

```html
<li>
  <strong>Built for large folders.</strong> In
  <a href="https://github.com/SamisDone/Fileverge/blob/main/docs/testing.md#large-folder-stress-run"
    >our test</a
  >, 100,000 files (5 GB) were compared in about 4 seconds on a laptop SSD with the files already cached,
  using 208 MB of memory. Cancelling stops at once.
</li>
```

The anchor `#large-folder-stress-run` is GitHub's slug for the heading `## Large-folder stress run` in `docs/testing.md`.

## Steps

1. Replace the `<li>` above with the target `<li>`.
2. Run `pnpm exec prettier --write site/index.html`.

## Scope bounds

Change no other list item. Do not change the numbers.

## Verification

- `grep -n "docs/testing.md#large-folder-stress-run" site/index.html` finds one line.
- `docs/testing.md` still has the heading `## Large-folder stress run`.
- `pnpm format:check` passes.
