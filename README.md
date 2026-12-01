# Fileverge

Compare two files or two folders and find out whether they really match. Fileverge is local-first and
read-only: it never modifies, moves or deletes anything in the locations it compares.

> Status: Phase 3 (file inspection). Compare two folders or files, sort, search and filter the results,
> and open any differing file to see a side-by-side text diff or a byte-level binary summary. Reports,
> history and presets (Phase 4) are not built yet. See [PRD.md](PRD.md) for the full product plan. Branding (name and logo) is pending
> review; the app icon is a neutral placeholder.

## Development

Prerequisites: Rust (stable, 1.92+), Node.js 22+, pnpm 10, and the
[Tauri 2 system dependencies](https://v2.tauri.app/start/prerequisites/) for your platform
(WebView2 and MSVC build tools on Windows; `libwebkit2gtk-4.1-dev` and friends on Linux).

```sh
pnpm install
pnpm tauri dev        # run the app with hot reload
pnpm tauri build      # installers: NSIS on Windows, .deb and AppImage on Linux
```

## Checks

| Command                                  | What it runs                                   |
| ---------------------------------------- | ---------------------------------------------- |
| `cargo test --workspace`                 | Engine unit tests and filesystem fixture tests |
| `cargo clippy --workspace --all-targets` | Rust lints                                     |
| `cargo fmt --all --check`                | Rust formatting                                |
| `pnpm typecheck`                         | TypeScript (strict)                            |
| `pnpm lint`                              | ESLint with type-aware rules                   |
| `pnpm format:check`                      | Prettier                                       |
| `pnpm bindings`                          | Regenerates `src/bindings` from the Rust types |

Some fixture tests depend on the platform: the locked-file test runs on Windows, the permission tests on
Linux, and the symbolic-link test needs Developer Mode (or administrator rights) on Windows; it reports
that it skipped itself otherwise. CI runs everything on both Windows and Linux.

## Architecture

```text
crates/engine     Comparison engine. No Tauri dependency; all comparison logic lives here.
  model.rs        Statuses, reasons, records, summary: the single source of truth, exported to TypeScript.
  validate.rs     Checks the two selected locations (file vs folder, existence, same path).
  scan.rs         Recursive, read-only listing. Never follows symbolic links.
  matching.rs     Pairs entries by relative path under the case policy; path normalisation lives here.
  hash.rs         Streaming SHA-256 that rejects files changed since the scan or during the read.
  compare.rs      Classifies pairs and verifies same-size files with a bounded pool of workers.
  summary.rs      Counts, always derived from the records.
  query.rs        Filters, searches and sorts a finished report into an index list for display.
  inspect.rs      Explains one differing file pair on demand: text detection, line diff with changed
                  segments, or the offset where binary contents part ways.
src-tauri         Thin command layer: validation, a thread per comparison, throttled progress events
                  over a channel, paged queries over results, file inspection (one at a time, cancelled
                  when the user moves on), "show in folder" and copy to clipboard.
                  Comparisons are kept in memory for now.
src               React + Tailwind interface. Displays and coordinates; performs no comparison logic.
                  The results table and the text diff are virtualised; the table fetches only the
                  pages it shows.
src/bindings      TypeScript types generated from Rust by ts-rs. Do not edit by hand.
```

### How a file is classified

1. Sizes differ → **Different** (no hashing needed).
2. Sizes match → both files are hashed with SHA-256, streamed in 256 KiB chunks.
3. Hashes match → **Identical**; otherwise **Different**.

A file is only ever **Identical** when both sides were read completely and hashed. Anything that prevents
that is **Unable to compare** with a reason: permission denied, file in use, disappeared, changed during
the comparison (size or modification time differs from the scan, before or after reading), unreadable
parent folder, or the run was cancelled before the file was checked.

### Inspecting a differing file

Open a **Different** file pair (Enter, double-click, **Compare contents** in the details panel, or the
context menu) to see how the two files differ. Comparing two individual files that differ opens this
view straight away. Esc goes back to the results; Alt+Down and Alt+Up move between differences.

- **Text is detected by content**, not by file extension: UTF-8 (with or without a byte order mark) and
  UTF-16 with a byte order mark are shown as text. Anything containing a zero byte is binary. Other
  encodings, such as Windows-1252, are not guessed at; they get the binary summary.
- **Lines are compared without their line breaks**, so a file saved with CRLF does not show every line as
  changed. Differences the lines cannot show (encoding, byte order mark, line breaks, the final line
  break) are stated above the diff. A file that differs only in those says so.
- **Changed lines** are paired side by side and the changed words inside them are marked. Lines that
  share almost nothing are treated as rewritten and not marked word by word. Line alignment is given two
  seconds; past that, the files are aligned more coarsely and the view says so.
- **Binary files**, and files over 4 MB, get a byte-level summary: where the contents first differ, or
  that one file is the other with more bytes appended, plus sizes, hashes and timestamps.
- **Inspection reads the files again.** If either file's size or modification time no longer matches the
  comparison, the view refuses to show it and asks for the comparison to be run again, so stored results
  are never presented as the current state of the disk. Reading is cancelled when the user moves on.

### Decisions worth knowing

- **Symbolic links** (and Windows junctions) are reported as **Skipped** and never followed, which
  prevents loops and escaping the selected folder. A link the user selects directly is followed.
- **Case policy** defaults to the platform: case-insensitive on Windows, case-sensitive on Linux. Under
  case-insensitive matching, names that collide on one side are reported rather than guessed. Under
  case-sensitive matching, names that differ only in case are flagged with a note.
- **Modification times** are compared with a two-second tolerance, because FAT32 drives store
  times at that precision. A time difference is a note, never a content verdict.
- **Folders the other side could not list**: a file present on one side inside a folder that could not
  be listed on the other is **Unable to compare**, not "only left/right"; its absence is unknown.
- **Cancellation** leaves unchecked files as Unable to compare and marks the run Cancelled.
- **Unicode normalisation** is not applied: names that look alike but are encoded differently (NFC vs NFD)
  are treated as different paths.
- **Results queries** run in Rust. The latest view of a comparison (filter, search, sort) is cached, so
  scrolling fetches pages without re-sorting. Missing sizes and times sort last in either direction.
- **Clipboard and "show in folder"** are called from Rust only; the web view has no clipboard,
  filesystem or shell permissions.
- The bundle identifier `app.fileverge.desktop` is provisional until the name is reviewed.
