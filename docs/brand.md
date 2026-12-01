# Brand: research and logo concepts

Phase 0 of the PRD (§11). Nothing here is legal advice, and no search below clears the name.

## Name research (2026-12-01)

The name **Fileverge** was kept by the product owner after these findings.

| Check                   | Finding                                                                                                                                                                                                                                                                           |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Exact name on the web   | **fileverge.com** is a live site titled "FileVerge – Cloud File Management Reimagined" (a blue ring around a folder as its icon). XDMS lists a "FileVerge" component in a document-management architecture page that refused automated access. Both are file-management software. |
| Similar names           | Fileverse (a separate company), FileVer (a Windows file-version utility).                                                                                                                                                                                                         |
| Trademarks              | Trademarkia: no results for "fileverge". USPTO, WIPO Global Brand Database and EUIPO need a browser (JavaScript or a CAPTCHA) and were not searched; check them by hand before any commercial launch.                                                                             |
| Domains (RDAP)          | `fileverge.com` registered. `.app`, `.io`, `.dev`, `.net`, `.org` returned no registration; confirm with a registrar.                                                                                                                                                             |
| Direct competitors seen | WinMerge, Meld, KDiff3, FreeFileSync, Beyond Compare, Araxis Merge, Kaleidoscope, and "Copy Verification Report", a read-only macOS folder comparison app.                                                                                                                        |

## Logo research

Icons looked at directly, from the projects' own sources: fileverge.com (gradient ring split
diagonally, folder inside), Meld (two interlocking swirls), FreeFileSync (green circular arrows),
KDiff3 (two-column document with opposing arrows), WinMerge (chrome wordmark).

Avoided, because competitors or clichés already own them: rings and circles, folders, circular
"sync" arrows, swirls and yin-yang shapes, documents with arrows, Venn circles, magnifying glasses,
shields, folder-and-checkmark, gradients and sparkles.

Direction: an original geometric mark about two copies and the thing that proves they are the same,
built on a 64-unit grid, flat, in two colours that also work as one.

Palette used in the concepts: ink `#15181c`, paper `#f4f5f6`, deep green `#1e6b5a` (light
backgrounds) and `#5cbf9f` (dark backgrounds). Green is the app's "identical" colour family and is
distinct from the blue used by fileverge.com. Wordmark: Inter Tight Semibold, tracking −2%.

## Concepts

The concepts are drawn on a review canvas (private to the owner until shared). The SVG geometry is
below so it can be rebuilt exactly.

### A · Fitted halves

- **Idea.** A square split by one stepped gap into an F and its exact complement. Two parts fit
  together only if they match.
- **Construction.** 64-unit square, outer radius 12. F: spine 22 wide, top arm 16 tall, middle arm
  12 tall ending at x 44. Gap 4 units everywhere. Paths:
  `M12 0H52A12 12 0 0 1 64 12V16H22V34H44V46H22V64H12A12 12 0 0 1 0 52V12A12 12 0 0 1 12 0Z` and
  `M26 20H64V52A12 12 0 0 1 52 64H26V50H48V30H26Z`.
- **Small sizes.** Fills its tile, so it is the strongest app icon. At 16 px the gap is one pixel,
  and the F is still readable.
- **Monochrome.** The gap alone draws the F.
- **Similarity risk: medium to high.** Letter-in-a-square marks are common: Flipboard's stepped F
  on a square and Facebook's former square "f" come to mind. Distinctive in its gap construction,
  but at a glance it can read as "another F tile".

### B · Mirrored trees

- **Idea.** Two folder hierarchies, indented the same way, reflected across the gap where they are
  compared. It shows what Fileverge does: lay two structures side by side and check that they agree.
- **Construction.** Four rows 10 units tall, 4 apart. Left rows end at x 30, right rows start at x 34.
  Indents of 0, 8, 16 and 8 units (root, child, grandchild, child), radius 2.
- **Small sizes.** At 16 px the rows become 2.5 px stripes with 1 px gaps; the mirrored, stepped
  outline still holds.
- **Monochrome.** Works; the two sides are told apart by the central gap, not by colour.
- **Similarity risk: low.** No competitor uses it. It can be read as a stack or a bar chart without
  context; next to the name it reads as two lists.

### C · Tally

- **Idea.** An equals sign cut like a split tally stick: medieval tallies were notched and split in
  two so each side kept a half, and matching the notches proved the records agreed. Here both bars
  carry the same notches.
- **Construction.** Two bars 56 × 14 units, 8 apart; V-notches 6 wide and 5 deep at x 16, 26 and 44
  on the edges facing each other. Paths:
  `M4 14H60V28H47L44 23L41 28H29L26 23L23 28H19L16 23L13 28H4Z` and
  `M4 36H13L16 41L19 36H23L26 41L29 36H41L44 41L47 36H60V50H4Z`.
- **Small sizes.** Below 24 px the notches disappear and it reads as a plain "=", which is still
  the right meaning.
- **Monochrome.** Works.
- **Similarity risk: low to medium.** An equals sign belongs to no one, so conflicts are unlikely,
  but it is also less ownable: calculator and maths apps use it.

The similarity assessments come from the icons named above and general familiarity with software
marks, not from a reverse-image or trademark design search; do that for the chosen concept before
it is final.

## Decision

On 2026-12-01 the product owner approved **concept B, mirrored trees**. Concepts A and C are kept above
for the record.

## Assets

Everything is generated by `python branding/build.py` from the definitions at the top of that file
(grid, rows, gaps, palette, tile and logo proportions). Edit those and rebuild; never edit the outputs.

| Output                                     | Contents                                                                                                                                                   |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `branding/svg/logo*.svg`                   | Primary logo: symbol and wordmark side by side. Colour on light (`logo.svg`), colour on dark (`-dark`), monochrome ink (`-mono`) and white (`-mono-white`) |
| `branding/svg/symbol*.svg`                 | Standalone symbol, same four variants                                                                                                                      |
| `branding/svg/wordmark*.svg`               | Wordmark alone, same four variants                                                                                                                         |
| `branding/svg/app-icon.svg`, `favicon.svg` | The symbol on an ink tile, readable on light and dark taskbars                                                                                             |
| `branding/png/`                            | PNG exports: symbols at 64, 256 and 1024 px, logos 128 px tall, the app icon at 256 and 1024 px, `favicon.ico`                                             |
| `src-tauri/icons/`                         | The icons the installers use: PNGs at 32, 128, 256 and 512 px and a Windows `.ico` with nine sizes from 16 to 256 px                                       |
| `crates/engine/src/brand/`                 | The mark and favicon embedded in HTML reports                                                                                                              |
| `src/components/BrandMark.tsx`             | The mark in the app's title bar                                                                                                                            |

At 48 px and below, icons are laid out on whole pixels (row heights, gaps and indents rounded and kept
at least one pixel) instead of being scaled down, so the four rows stay separate at 16 px.

The wordmark is Inter Tight SemiBold with −2% tracking and the font's own kerning, stored as outlines in
`branding/wordmark.json` by `branding/outline_wordmark.py`, so building needs no font. Inter Tight is
© The Inter Project Authors, under the SIL Open Font License 1.1, which allows logos made from its
outlines.

Colours: ink `#15181c`, paper `#f4f5f6`, green `#1e6b5a` on light backgrounds and `#5cbf9f` on dark.
The green is for the logo only; in the interface, status colours stay as they are.
