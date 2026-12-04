<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/banner-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/media/banner-light.svg">
    <img alt="Fileverge. Do these copies really match?" src="docs/media/banner-light.svg" width="880">
  </picture>
</p>

<p align="center">
  A desktop app for Windows and Linux that compares two folders or two files, reads both copies to check their contents, and tells you exactly what differs and why. It never changes your files.
</p>

<p align="center">
  <a href="https://fileverge.pages.dev"><strong>Download Fileverge</strong></a> ·
  <a href="https://fileverge.pages.dev/#install">Install guide</a> ·
  <a href="https://github.com/SamisDone/Fileverge/releases/latest">Latest release</a>
</p>

<p align="center">
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-15181c?style=flat-square">
  <img alt="Linux: AppImage and deb" src="https://img.shields.io/badge/Linux-AppImage%20%7C%20deb-15181c?style=flat-square">
  <img alt="Read-only" src="https://img.shields.io/badge/your%20files-read%20only-15181c?style=flat-square">
  <img alt="Local-first, works offline" src="https://img.shields.io/badge/local--first-works%20offline-15181c?style=flat-square">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-15181c?style=flat-square"></a>
  <img alt="Built with Tauri 2 and Rust" src="https://img.shields.io/badge/Tauri%202-Rust%20%2B%20React-1e6b5a?style=flat-square&labelColor=15181c">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/img/home-dark.webp">
    <img alt="Fileverge's results for a backup check of a Documents folder. The verdict reads: the backup does not match the original, 1 file could not be compared, 3 different, 6 missing from the backup. Below are status filters with counts and a table of every file with its status, sizes, dates and the reason for its status." src="site/img/home-light.webp" width="880">
  </picture>
</p>

## Why

Copying files is easy. Knowing that the copy is complete is not. A backup drive can be missing everything added since last month, a copy can stop halfway through a large video, and a file another program had open may not have been copied at all.

Names, sizes and dates can all look right while the contents are wrong. Fileverge reads both copies of every file that could be the same and compares their SHA-256 hashes. A file is called identical only when that check succeeded. Everything else gets a status and a reason you can read, and nothing in either location is ever written to.

## Contents

- [See it work](#see-it-work)
- [How it works](#how-it-works)
- [What the results mean](#what-the-results-mean)
- [Presets and exclusion rules](#presets-and-exclusion-rules)
- [Reports and history](#reports-and-history)
- [Install](#install)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Privacy and safety](#privacy-and-safety)
- [Development](#development)
- [License](#license)

## See it work

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/tour-dark.gif">
    <img alt="An animation of a backup check: the two folders are chosen, the comparison scans and verifies the files, the results appear, they are filtered to the files that are not identical, and a changed text file is opened side by side." src="docs/media/tour-light.gif" width="880">
  </picture>
</p>

The screenshots show Fileverge's own interface displaying real engine results. The engine compared two demo folders built for the purpose (shown as `C:\Users\Alex\Documents` and `E:\Backup\Documents`): a Documents folder and a backup of it in which a photo was cut short, a spreadsheet and a thesis chapter were edited, six files were never copied, and a tax return was held open by another program while the comparison ran.

## How it works

### 1. Choose two folders or two files

Drop them onto the window, paste their paths, or browse. Pick a preset for what the comparison is for, and press <kbd>Ctrl</kbd>+<kbd>Enter</kbd>. The exclusion rules that will apply are shown before you start.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="site/img/choose-dark.webp">
  <img alt="The New comparison screen with C:\Users\Alex\Documents on the left and E:\Backup\Documents on the right, the Backup verification preset chosen, and a Compare button." src="site/img/choose-light.webp" width="880">
</picture>

While it runs, Fileverge shows the stage it is in (scanning each side, then verifying contents), how many file pairs and bytes it has checked, and the file it is reading. Cancelling stops it within a fraction of a second, and the results then say exactly which files were not checked.

### 2. Read the verdict, then the details

One sentence answers the question: the copies match, or they don't and here is how many of each problem. Below it, every file has a status. Filter by status, search paths with <kbd>Ctrl</kbd>+<kbd>F</kbd>, sort any column, and select a file to see its full paths, sizes, modification times and SHA-256 hashes on both sides.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="site/img/details-dark.webp">
  <img alt="The results filtered to the 11 files that are not identical: receipts and photos missing from the backup, a spreadsheet and a thesis chapter that differ, and a tax return that could not be compared because another program had it open. The details panel shows one missing receipt." src="site/img/details-light.webp" width="880">
</picture>

### 3. See what changed inside a file

Open a file that differs with <kbd>Enter</kbd> or a double-click. Text files are shown side by side with the changed words marked; <kbd>Alt</kbd>+<kbd>↓</kbd> and <kbd>Alt</kbd>+<kbd>↑</kbd> move between changes and <kbd>Esc</kbd> goes back to the results.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="site/img/diff-dark.webp">
  <img alt="Two versions of chapter-3.md side by side. One line differs in a single word, twelve against ten, and three lines exist only in the original." src="site/img/diff-light.webp" width="880">
</picture>

- **Text is recognised by its content**, not its extension: UTF-8 (with or without a byte order mark) and UTF-16 with a byte order mark. Other encodings, such as Windows-1252, aren't guessed at.
- **Line breaks are compared separately.** A file saved with CRLF doesn't show every line as changed; a difference in encoding, line breaks or the final line break is stated above the text instead.
- **Binary files, and files over 4 MB**, get a short summary: where the contents first differ, or that one file is the other with bytes added at the end, plus sizes, hashes and dates.
- **The files are read again** when you open them. If either one has changed since the comparison, Fileverge says so and asks you to compare again, rather than showing old results as if they were current.

## What the results mean

| Status                         | Meaning                                                                                                                                                                                                      |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Identical**                  | Both copies were read completely and their SHA-256 hashes match.                                                                                                                                             |
| **Different**                  | The sizes differ, the contents differ, or one side is a file and the other a folder.                                                                                                                         |
| **Only left** / **Only right** | The file or folder exists on one side only. In a backup check, the verdict and reports call these _missing from the backup_ and _only in the backup_.                                                        |
| **Unable to compare**          | Fileverge couldn't verify it, and says why: permission denied, in use by another program, it disappeared, it changed while being read, its folder couldn't be listed, or the comparison was cancelled first. |
| **Skipped**                    | A symbolic link or a special system file. Links are listed, never followed.                                                                                                                                  |
| **Excluded**                   | It matched one of your exclusion rules. The rule is shown next to it.                                                                                                                                        |

How a pair of files is checked:

1. If the sizes differ, the files are different. Nothing needs to be read.
2. If the sizes match, both files are read in 256 KiB chunks and hashed with SHA-256, a few pairs at a time.
3. Before and after reading, the size and modification time are checked against the scan. If either changed, the file is _unable to compare_, never identical.
4. If the hashes match, the files are identical. Otherwise they are different.

Some decisions worth knowing:

- **Modification times** are compared with a two-second tolerance, because FAT32 drives store them at that precision. A time difference is shown as a note on an identical file. It never makes a file different.
- **Letter case** follows the platform by default: `Report.pdf` and `report.pdf` are the same file on Windows and two files on Linux. You can change this in Settings. When names collide on one side, Fileverge reports the collision rather than guessing which file to compare.
- **A file next to a folder that couldn't be read** on the other side is _unable to compare_, not _only left_ or _only right_: whether it exists over there is unknown.
- **Names that look alike but are encoded differently** (Unicode NFC and NFD) are treated as different files.

## Presets and exclusion rules

A preset says what the comparison is for. Every preset checks content the same way.

- **General** compares everything.
- **Backup verification** treats the left side as the original and the right side as the backup. Files missing from the backup make it fail; files that exist only in the backup are listed but aren't a failure.
- **Developer project** starts with `.git/`, `node_modules/`, `dist/`, `build/`, `.next/` and `coverage/` excluded.

Each preset has its own exclusion rules, edited in Settings:

| Rule                    | Leaves out                                                                |
| ----------------------- | ------------------------------------------------------------------------- |
| `Thumbs.db`             | any file or folder with that name, at any depth                           |
| `node_modules/`         | folders with that name only                                               |
| `*.log`, `~$*`          | names matching the wildcards (`*` for any run of characters, `?` for one) |
| `docs/build`, `/target` | that path from the top of the compared folder                             |
| `src/**/*.snap`         | `**` stands for any number of folders in an anchored rule                 |

Rules follow the comparison's letter-case setting, so an entry is excluded on both sides or on neither, and they apply to folder comparisons only. Nothing is left out silently: every excluded file or folder appears in the results with the rule that matched it, an excluded folder is listed once and never opened, and a verdict that says everything matches also says how many items were excluded.

## Reports and history

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="site/img/report-dark.webp">
  <img alt="An HTML report of the same backup check: the verdict, both locations, a summary table with the counts for each status, the settings used, and the file that could not be compared with the system's message." src="site/img/report-light.webp" width="880">
</picture>

**Export** (<kbd>Ctrl</kbd>+<kbd>S</kbd> for HTML, or the Export menu for CSV) saves a report of the whole comparison, whatever filter is on screen.

- **HTML reports** are a single file with no scripts and nothing loaded from elsewhere. They open in any browser, follow its light or dark theme, and print cleanly. They state the preset, the letter-case setting and the exclusion rules, list files by status with their hashes, and include the system's own message for anything that couldn't be read.
- **CSV reports** have one row per file. They are UTF-8 with a byte order mark so spreadsheet programs show non-English names correctly, and timestamps include their time-zone offset. A file name that a spreadsheet would run as a formula (starting with `=`, `+`, `-` or `@`) gets a leading apostrophe.
- **Incomplete runs are marked.** A cancelled or failed comparison says so at the top of the report and in its file name.
- **Reports are never saved inside a compared folder.** That would change the folder you are verifying, so Fileverge asks you to choose another place.

**History** keeps every comparison, with its results, in a local database. Open one to browse or export it again; a notice says these are saved results, and opening a file still checks that it hasn't changed since. **Compare again** repeats a comparison with its original preset and rules, so the two runs are comparable. Settings sets how many comparisons are kept (10 to 100), and History shows the space they take.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="site/img/history-dark.webp">
  <img alt="The History screen with two saved comparisons: a backup check that did not match and a developer project comparison with one different file, each with Open, Compare again and Delete buttons." src="site/img/history-light.webp" width="880">
</picture>

## Install

The **[download page](https://fileverge.pages.dev)** offers the right file for your system and lists every file's size and SHA-256 checksum. The same files and checksums are on the [latest release](https://github.com/SamisDone/Fileverge/releases/latest).

### Windows 10 and 11

1. Download `Fileverge_0.2.1_x64-setup.exe` and open it. It installs for your account, without administrator rights.
2. Windows may show **Windows protected your PC**. Click **More info**, then **Run anyway**. SmartScreen shows this for apps that aren't signed with a paid certificate and haven't been downloaded by many people yet, and Fileverge's installer isn't signed. To check your download, compare its checksum with the published one:

   ```powershell
   Get-FileHash .\Fileverge_0.2.1_x64-setup.exe
   ```

3. Fileverge needs Microsoft Edge WebView2, which Windows 11 and up-to-date Windows 10 already have. If it's missing, the installer downloads it once. Fileverge itself goes online only for updates: to check for a new version if you allow it, and to download one when you press Install.

### Linux (64-bit, glibc 2.35 or newer)

Ubuntu 22.04, Debian 12, Fedora 36 and later.

```sh
# Debian, Ubuntu and their relatives
sudo apt install ./Fileverge_0.2.1_amd64.deb

# Anywhere else
chmod +x Fileverge_0.2.1_amd64.AppImage
./Fileverge_0.2.1_amd64.AppImage
```

If the AppImage doesn't start, install FUSE 2: `libfuse2` on Ubuntu 22.04, `libfuse2t64` on 24.04 and later. To check a download, run `sha256sum` on it and compare.

Fileverge offers new versions itself if you allow update checks: it installs them in place and restarts. You can also install the new version over the old one. Either way, your settings and history are kept. Version 0.1.0 has no updater, so install the latest version over it by hand once.

## Keyboard shortcuts

| Keys                                                                                             | Action                                            |
| ------------------------------------------------------------------------------------------------ | ------------------------------------------------- |
| <kbd>Ctrl</kbd>+<kbd>N</kbd>                                                                     | New comparison                                    |
| <kbd>Ctrl</kbd>+<kbd>Enter</kbd>                                                                 | Start the comparison                              |
| <kbd>F5</kbd>                                                                                    | Compare again                                     |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>                                                                     | Search the results                                |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Page Up</kbd> <kbd>Page Down</kbd> <kbd>Home</kbd> <kbd>End</kbd> | Move through the results                          |
| <kbd>Enter</kbd>                                                                                 | Open the selected file's contents, or its details |
| <kbd>Ctrl</kbd>+<kbd>C</kbd>                                                                     | Copy the selected file's path                     |
| <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key                                                  | Actions for the selected file                     |
| <kbd>Alt</kbd>+<kbd>↓</kbd> / <kbd>Alt</kbd>+<kbd>↑</kbd>                                        | Next / previous difference in a file              |
| <kbd>Esc</kbd>                                                                                   | Back from a file's contents to the results        |
| <kbd>Ctrl</kbd>+<kbd>S</kbd>                                                                     | Save an HTML report                               |
| <kbd>Ctrl</kbd>+<kbd>H</kbd>                                                                     | History                                           |
| <kbd>Ctrl</kbd>+<kbd>,</kbd>                                                                     | Settings                                          |

The same list is in Settings.

## Privacy and safety

- **Read-only.** Fileverge opens the files it compares for reading only. It has no copy, sync, merge or delete function.
- **Local.** No account, no server, no telemetry. It works offline.
- **Update checks only with permission.** The first time it starts, Fileverge asks whether it may check for a new version when it starts. The check asks GitHub for one small file and sends nothing about you or your files. Nothing is installed until you press Install, and every update's signature is verified first. Change the answer in Settings → Updates.
- **What it stores.** Settings and history live in one SQLite file, `fileverge.sqlite3`, in `%APPDATA%\app.fileverge.desktop` on Windows and `~/.local/share/app.fileverge.desktop` on Linux. History holds paths, sizes, dates and hashes, never the contents of your files. Uninstalling leaves the folder in case you reinstall; delete it to remove everything.
- **Limited permissions.** The interface can't touch the file system, the clipboard or the shell. Those go through a small set of Rust commands.

## Development

Fileverge is a [Tauri 2](https://v2.tauri.app) app: a Rust comparison engine and a React and TypeScript interface.

You need Rust (stable, 1.92 or later), Node.js 22 or later, pnpm 10, and the [Tauri system dependencies](https://v2.tauri.app/start/prerequisites/) for your platform (WebView2 and the MSVC build tools on Windows, `libwebkit2gtk-4.1-dev` and its companions on Linux).

```sh
pnpm install
pnpm tauri dev      # run the app with hot reload
pnpm tauri build    # installers: NSIS on Windows, .deb and AppImage on Linux
```

### Checks

| Command                                  | What it runs                                                                                          |
| ---------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `cargo test --workspace`                 | Engine unit tests, end-to-end tests on real temporary folders, and the app's store and settings tests |
| `cargo clippy --workspace --all-targets` | Rust lints                                                                                            |
| `cargo fmt --all --check`                | Rust formatting                                                                                       |
| `pnpm typecheck`                         | TypeScript in strict mode                                                                             |
| `pnpm lint`                              | ESLint with type-aware rules                                                                          |
| `pnpm format:check`                      | Prettier                                                                                              |
| `pnpm bindings`                          | Regenerates `src/bindings` from the Rust types                                                        |

CI runs all of them on Windows and Linux for every push. Some tests depend on the platform: the locked-file test runs on Windows, the permission and FIFO tests on Linux, and the symbolic-link tests need Developer Mode on Windows (they report that they skipped themselves otherwise). [docs/testing.md](docs/testing.md) maps every edge case in the product plan to its test and records the large-folder measurements: 100,000 files and 5 GB compared in 4.3 seconds with 208 MB of memory, on a warm cache. It also lists the checks that need real hardware, such as external and network drives.

### How the code is laid out

```text
crates/engine     The comparison engine. No Tauri dependency; all comparison logic lives here.
  model.rs        Statuses, reasons, records and the summary, exported to TypeScript.
  validate.rs     Checks the two chosen locations: both files or both folders, existing, not the same.
  scan.rs         Recursive, read-only listing. Never follows symbolic links.
  matching.rs     Pairs entries by relative path under the letter-case setting.
  exclude.rs      Exclusion rules.
  hash.rs         Streaming SHA-256 that rejects files changed since the scan or during the read.
  compare.rs      Classifies pairs and verifies same-size files with a bounded pool of workers.
  summary.rs      Counts, always derived from the records.
  query.rs        Filters, searches and sorts results for display.
  inspect.rs      Explains one differing pair on demand: text diff or where binary contents part ways.
  describe.rs     Every sentence explaining a result, and the verdict. The interface and the reports
                  both use these, so a report says what the screen said.
  report.rs       CSV and HTML reports.
src-tauri         The command layer: a thread per comparison, throttled progress over a channel,
                  paged results, file inspection, export, "show in folder" and the clipboard.
  store.rs        The SQLite file: settings, and history with each comparison's results.
  settings.rs     Saved preferences, tidied and range-checked before they are stored.
src               The React and Tailwind interface. It displays and coordinates; it never compares.
                  The results table and the text diff are virtualised and fetch only what they show.
src/bindings      TypeScript types generated from Rust by ts-rs. Don't edit by hand.
branding          The logo's single source: build.py writes every logo file, the app icons and the
                  README banner. See docs/brand.md.
site              The download website, fileverge.pages.dev.
```

### Releasing

1. Update the version in `package.json`, `src-tauri/tauri.conf.json` and both crates' `Cargo.toml`, and add the release to [CHANGELOG.md](CHANGELOG.md).
2. Do the checks in [docs/testing.md](docs/testing.md) that need real hardware.
3. Push a tag such as `v0.2.0`. The Release workflow runs the tests, builds the installers on GitHub Actions, attaches them to a draft release and adds their SHA-256 checksums to its notes.
4. Install from the draft, then publish it.

### The website

[site/](site/) is one page of plain HTML, CSS and JavaScript with no build step. It reads the latest GitHub release for the download links, file sizes and checksums, so publishing a release updates it without redeploying. If GitHub can't be reached, every button falls back to the release page. It is hosted on Cloudflare Pages; to publish a change to the page itself:

```sh
npx wrangler pages deploy site --project-name fileverge --branch main
```

To preview it locally, serve the folder with any static server, for example `python -m http.server -d site`.

## License

Fileverge is released under the [MIT License](LICENSE). The wordmark's letterforms come from Inter Tight, used under the SIL Open Font License 1.1 (see [docs/brand.md](docs/brand.md)).
