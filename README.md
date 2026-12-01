# Fileverge

Compare two files or two folders and find out whether they really match. Fileverge is local-first and
read-only: it never modifies, moves or deletes anything in the locations it compares.

> Status: Phase 2 (comparison workspace). Compare two folders or files, then sort, search, filter and
> inspect the results. Side-by-side text diffs (Phase 3), and reports, history and presets (Phase 4), are
> not built yet. See [PRD.md](PRD.md) for the full product plan. Branding (name and logo) is pending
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
src-tauri         Thin command layer: validation, a thread per comparison, throttled progress events
                  over a channel, paged queries over results, "show in folder" and copy to clipboard.
                  Comparisons are kept in memory for now.
src               React + Tailwind interface. Displays and coordinates; performs no comparison logic.
                  The results table is virtualised and fetches only the pages it shows.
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
