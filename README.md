# Fileverge

Compare two files or two folders and find out whether they really match. Fileverge is local-first and
read-only: it never modifies, moves or deletes anything in the locations it compares.

> Status: release candidate 0.1.0. Everything in the MVP plan is built, including the approved logo. See
> [PRD.md](PRD.md) for the product plan, [CHANGELOG.md](CHANGELOG.md) for what each version contains and
> [docs/brand.md](docs/brand.md) for the name and logo research.

## Install

Installers are attached to each [GitHub release](https://github.com/SamisDone/Fileverge/releases).

- **Windows 10 and 11:** run `Fileverge_<version>_x64-setup.exe`. It installs for the current user and
  needs no administrator rights. Microsoft Edge WebView2 is part of Windows 11; on Windows 10 the
  installer downloads it if it is missing. The installer is not code-signed yet, so SmartScreen may
  warn about an unrecognised app: choose **More info → Run anyway**.
- **Linux (x86-64):** install the `.deb` on Debian and Ubuntu (`sudo apt install ./Fileverge_<version>_amd64.deb`),
  or make the AppImage executable (`chmod +x Fileverge_<version>_amd64.AppImage`) and run it anywhere.
  Built on Ubuntu 22.04, so distributions of that age or newer are supported.

Fileverge stores its settings and history in your user profile: `%APPDATA%pp.fileverge.desktop` on
Windows and `~/.local/share/app.fileverge.desktop` on Linux. Uninstalling leaves them; delete the folder
to remove them.

## Using Fileverge

1. **Choose two folders or two files.** Drop them onto the left and right fields, paste paths, or
   browse. Swap them with the button between the fields.
2. **Pick a preset.** General compares everything. Backup verification treats the left as the original
   and the right as the backup. Developer project leaves out version control data, dependencies and
   build output. The rules that will be applied are shown before you start.
3. **Compare** (Ctrl+Enter). Progress, the file being verified and the time taken are shown; cancel at
   any point and the results say what was not checked.
4. **Read the verdict, then the results.** Filter by status, search paths (Ctrl+F), sort any column, and
   select a result for its details: sizes, times, SHA-256 hashes, and why it has its status.
5. **Open a differing file** (Enter or double-click) to see a side-by-side text diff or, for binary
   files, where the contents part ways.
6. **Export a report** (Ctrl+S for HTML, or the Export menu for CSV) to keep or share.
7. **Come back later.** History keeps past comparisons with their results; open one, or compare the same
   locations again with the same settings.

Every keyboard shortcut is listed in Settings.

## How a file is classified

1. Sizes differ → **Different** (no hashing needed).
2. Sizes match → both files are hashed with SHA-256, streamed in 256 KiB chunks.
3. Hashes match → **Identical**; otherwise **Different**.

A file is only ever **Identical** when both sides were read completely and hashed. Anything that prevents
that is **Unable to compare** with a reason: permission denied, file in use, disappeared, changed during
the comparison (size or modification time differs from the scan, before or after reading), unreadable
parent folder, or the run was cancelled before the file was checked.

## Inspecting a differing file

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

## Presets and exclusion rules

A preset says what the comparison is for. **General** compares everything. **Backup verification** treats
the left side as the original and the right as the backup: files missing from the backup make it fail,
files only in the backup are listed but do not. **Developer project** starts with `.git/`,
`node_modules/`, `dist/`, `build/`, `.next/` and `coverage/` excluded. Every preset verifies content the
same way; each has its own exclusion rules, edited in Settings and shown before every comparison.

- `name` matches a file or folder with that name anywhere; `name/` matches folders only.
- `*` and `?` are wildcards within a name (`*.log`, `~$*`).
- A rule with a `/` inside is anchored at the compared folder (`docs/build`, `/target`); there, `**` is any
  number of folders (`src/**/*.snap`).
- `\` reads as `/`, blank lines are ignored, and names follow the comparison's letter-case policy, so an
  entry is excluded on both sides or on neither. Folder comparisons only.
- **Nothing is excluded silently.** Each excluded file or folder is a result with status **Excluded** and
  the rule that matched; an excluded folder is listed once and never entered. Excluded items are counted
  separately and never as "examined", and a verdict that says everything matches also says how many items
  were excluded.

## Reports and history

- **Export** (Ctrl+S for HTML) writes a CSV or HTML report of the whole comparison, whatever filter is on
  screen. Reports use the same sentences as the interface, state the preset, letter-case policy and
  exclusion rules, and mark cancelled or failed comparisons as incomplete, in the file name as well.
- **HTML reports** are a single file with no scripts or external resources, readable in any browser, in
  light or dark, and in print. Identical files are listed in a collapsed section, or only counted if
  Settings says so. Times are in the time zone of the computer that wrote the report, which it states.
- **CSV reports** are UTF-8 with a byte order mark (so spreadsheet programs read non-English names), CRLF
  line breaks and RFC 3339 timestamps with their offset. Text that a spreadsheet would run as a formula
  (starting with `=`, `+`, `-`, `@`) gets a leading apostrophe.
- **Reports are never written inside a compared folder.** That would change the folder being verified;
  the export is refused with an explanation.
- **History** keeps every comparison that finished, was cancelled or failed, with its results, in a
  local SQLite database. Opening one shows its results with a notice that they are saved results, not
  the current state of the disk; inspecting a file still refuses if the file has changed since. **Compare
  again** repeats it with its original preset and rules, so the two runs are comparable.

## Decisions worth knowing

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
- The bundle identifier `app.fileverge.desktop` is kept: settings and history live in a folder named
  after it, so changing it would orphan them.
- **Logo assets** are all generated by `python branding/build.py` (Pillow and numpy) from the
  definitions at the top of that file: the SVGs and PNGs in `branding/`, the app icons in
  `src-tauri/icons/`, and the copies embedded in the app and in HTML reports. Edit the definitions and
  rebuild; never edit the outputs.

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
that it skipped itself otherwise. CI runs everything on both Windows and Linux. What is tested, the
large-folder measurements and the checks done by hand are in [docs/testing.md](docs/testing.md).

## Releasing

1. Update the version in `package.json`, `src-tauri/tauri.conf.json` and both crates' `Cargo.toml`, and
   add the release to [CHANGELOG.md](CHANGELOG.md).
2. Do the checks in [docs/testing.md](docs/testing.md) that need real hardware.
3. Push a tag such as `v0.1.0`. The Release workflow runs the tests, builds the Windows and Linux
   installers on GitHub Actions and attaches them to a draft release.
4. Check the draft, install from it, and publish it.

Running the Release workflow by hand builds the installers as downloadable artifacts without a
release.

## Architecture

```text
crates/engine     Comparison engine. No Tauri dependency; all comparison logic lives here.
  model.rs        Statuses, reasons, records, summary: the single source of truth, exported to TypeScript.
  validate.rs     Checks the two selected locations (file vs folder, existence, same path).
  scan.rs         Recursive, read-only listing. Never follows symbolic links.
  matching.rs     Pairs entries by relative path under the case policy; path normalisation lives here.
  hash.rs         Streaming SHA-256 that rejects files changed since the scan or during the read.
  exclude.rs      Exclusion rules: parsing and matching relative paths under the case policy.
  compare.rs      Classifies pairs and verifies same-size files with a bounded pool of workers.
  summary.rs      Counts, always derived from the records.
  query.rs        Filters, searches and sorts a finished report into an index list for display.
  inspect.rs      Explains one differing file pair on demand: text detection, line diff with changed
                  segments, or the offset where binary contents part ways.
  describe.rs     Every sentence explaining a result, and the verdict for a whole comparison. The
                  interface and the reports both use these, so a report says what the screen said.
  report.rs       CSV and self-contained HTML reports.
src-tauri         Thin command layer: validation, a thread per comparison, throttled progress events
                  over a channel, paged queries over results, file inspection (one at a time, cancelled
                  when the user moves on), "show in folder", copy to clipboard and report export.
  store.rs        SQLite file in the app data folder: settings, and history with each comparison's
                  result records (never file contents). The newest N comparisons are kept.
  settings.rs     Saved preferences, tidied and range-checked before they are stored.
src               React + Tailwind interface. Displays and coordinates; performs no comparison logic.
                  The results table and the text diff are virtualised; the table fetches only the
                  pages it shows.
src/bindings      TypeScript types generated from Rust by ts-rs. Do not edit by hand.
```

## License

Fileverge is released under the [MIT License](LICENSE). The wordmark's letterforms come from Inter Tight,
used under the SIL Open Font License 1.1 (see [docs/brand.md](docs/brand.md)).
