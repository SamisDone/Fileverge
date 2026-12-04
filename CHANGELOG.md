# Changelog

## 0.2.1 — 2026-12-04

Clearer messages around updates. This is also the first version 0.2.0 can install by itself.

### Updates

- When GitHub's answer isn't update information (for example a Wi-Fi sign-in page in its place),
  Fileverge now says it could not read the update information, not that GitHub could not be reached.
- Check now, pressed while an update is installing, says so instead of announcing a new version.

## 0.2.0 — 2026-12-04

Fileverge can now tell you about new versions and install them, if you allow it.

### Updates

- The first time it starts, Fileverge asks whether it may check for a new version when it starts.
  Nothing goes online until you answer yes or press Check now, and the answer can be changed in
  Settings → Updates.
- A check asks GitHub for one small file and sends nothing about you or your files. A check that
  fails, for example offline, says nothing.
- When a newer version exists, a notice offers it: see what's new, install and restart, or later.
  Installing waits while a comparison runs, and every update's signature is verified first; one
  that doesn't verify is never installed.
- Settings → Updates shows the version and has Check now, which works whether or not automatic
  checks are on.
- Version 0.1.0 has no updater: install this version over it by hand once. Settings and history
  are kept.

## 0.1.0 — 2026-12-01

The first public version: compare two files or two folders and find out whether they really match.
Windows 10 and 11, and Linux (x86-64).

### Comparing

- Compare two folders recursively, or two individual files. Choose them by dropping, pasting a path or
  browsing; swap left and right with one click.
- Files of the same size are read completely and compared by SHA-256. A file is only called identical
  when both copies were read in full and matched; anything that prevented that is reported as unable
  to compare, with the reason.
- Results explain themselves: different size, same size but different content, missing on one side,
  permission denied, in use by another program, changed during the comparison, and more.
- Modification times are compared with a two-second tolerance (for FAT32 drives) and reported as a
  note, never as a content difference.
- Symbolic links are reported and never followed. Names that differ only in letter case follow the
  platform's rule by default (ignored on Windows, significant on Linux), and the choice is in Settings.
- Live progress with the current stage, counts, bytes read and the file being verified. Cancelling
  stops within a fraction of a second, and the results say exactly what was not checked.
- Nothing in either location is ever written, moved or deleted.

### Presets and exclusions

- Three presets: General; Backup verification, where files missing from the backup make it fail and
  extra files in the backup do not; and Developer project, which leaves out `.git/`, `node_modules/`,
  `dist/`, `build/`, `.next/` and `coverage/`.
- Exclusion rules for each preset, edited in Settings: names, folder-only rules, `*` and `?` wildcards
  and anchored paths with `**`. Excluded items are listed with the rule that matched and counted
  separately, so nothing is left out silently.

### Results

- A one-sentence verdict, the facts behind it, status filters with counts, path search and sortable
  columns. Large comparisons stay fast: 100,000 results sort and filter in milliseconds.
- A details panel with sizes, times and hashes for each side, "show in folder" and copy path.
- Open two differing files to see a side-by-side text diff with changed words marked and
  previous/next difference navigation (Alt+↑/↓). Differences the lines cannot show (encoding, line
  breaks, final line break) are stated. Binary files, and files over 4 MB, get a byte-level summary
  of where the contents part ways.

### Reports and history

- Export the results as an HTML report (a single file that opens in any browser and prints well) or a
  CSV spreadsheet. Both state the preset, settings and exclusions, and mark cancelled or failed
  comparisons as incomplete.
- History keeps past comparisons with their results on this computer. Open one to browse and export
  it, clearly marked as saved results, or compare the same locations again with the same settings.

### Identity

- The Fileverge mark, two folder trees mirrored across the line where they are compared, as the
  app icon, in the title bar and in HTML reports.

### Settings

- Light, dark or system theme; default preset; letter-case policy; how many files are verified at
  once; exclusion rules; how many comparisons history keeps; whether reports list identical files;
  and a list of keyboard shortcuts.

### Known limitations

- The installers are not code-signed yet, so Windows SmartScreen may warn on first run.
- Text is detected as UTF-8 or UTF-16 with a byte order mark; other encodings (such as Windows-1252)
  get the binary summary rather than a guessed text diff.
- Names that look the same but are encoded differently (Unicode NFC and NFD) are treated as different
  files.
- A file cannot be compared with a folder.
