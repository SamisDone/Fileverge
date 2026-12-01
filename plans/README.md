# unslop plans

Audit of `README.md` and the download website in `site/` on 2026-12-01.

- **Canon:** `public-2026.11.06-1`, checksum `2ff9cedd3abd8868acb8ea7c4fffa3b32cd6ed6971788ad3aca4a1a8d19ab78f`, fetched from the remote endpoint. Topics: copy, interface, process.
- **Detector:** the unslop plugin 1.0.3 detector, run on `site/` and on `README.md`.
- **Coverage:** none of the canon rules was bound to the detector, so every rule was applied by judgement, and the detector's own findings were checked one by one. This is a reviewed audit, not a machine pass.

Apply a plan with `unslop execute plans/NNN-….md`. Plans that change the design system go first. 008 was the only one; the owner delegated its decision on 2026-12-01. All eight plans are executed.

| #   | Plan                                                                                    | Rule         | Status                                               | Commit    |
| --- | --------------------------------------------------------------------------------------- | ------------ | ---------------------------------------------------- | --------- |
| 008 | [Settle the website's type scale](008-type-scale.md)                                    | J-10         | done, route B (`TOUCHES-DS`)                         | `41bdf36` |
| 001 | [Replace the unverified claim about other tools](001-no-unverified-competitor-claim.md) | XP-22b       | done                                                 | `f436bb7` |
| 002 | [Give the website's performance claim its source](002-source-the-performance-claim.md)  | DEC-5        | done                                                 | `baf6066` |
| 003 | [Press feedback on the website's buttons](003-press-feedback.md)                        | KR-10, KR-16 | done                                                 | `6b64271` |
| 004 | [Stop the Copy button and the hero line from moving the layout](004-no-layout-jumps.md) | ST-4         | done, with a corrected target (see the plan)         | `8ef6fd4` |
| 005 | [Touch-sized targets for the Copy buttons and standalone links](005-touch-targets.md)   | KR-3, J-5    | done, without the redundant font size (see the plan) | `5f01b07` |
| 006 | [No orphaned words at the end of paragraphs](006-paragraph-wrapping.md)                 | KR-7         | done                                                 | `c2a043f` |
| 007 | [Remove two dividers that spacing already provides](007-redundant-dividers.md)          | DEC-2        | done                                                 | `6da7b6e` |

## Discarded after verification

- **DS-2a**, 24 hex values in `site/style.css` lines 5–38. They are the site's token definitions, not uses. The file's opening comment records why: the site copies the app's tokens because it has no build step.
- **KR-19** (monospace): the file names, checksums and commands in monospace are inline code and copyable commands, which KR-19 allows.
- **KR-9** (image outlines): the screenshots share the page's background colour and need an edge.

## Checked and clean

- **Website interface:** no cards, shadows, gradients, icon-tile grids or labels above headings. No emoji or invented icons; the only mark is the approved logo. Headings and buttons are in sentence case, numerals are plain, and nothing animates on load. The FAQ disclosures show a chevron that turns. Contrast passes: muted text is about 5.9:1 in the light theme and 7:1 in the dark one. Indented lists keep their markers, and smooth scrolling isn't used.
- **Copy, website and README:** no false urgency, no service notes, no placeholders, no raw machine formats. The README states the screenshots' provenance: Fileverge's interface showing real engine results for demo folders.
