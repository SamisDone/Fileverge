# Testing

How Fileverge is tested before a release: the automated suites, the large-folder stress run and
what it measured, and the checks that still have to be done by hand on real hardware.

## Automated

| Suite             | Command                                          | Covers                                                                                        |
| ----------------- | ------------------------------------------------ | --------------------------------------------------------------------------------------------- |
| Engine unit tests | `cargo test -p fileverge-engine --lib`           | Exclusion rules, matching, hashing, queries, text diff, verdict wording, CSV and HTML reports |
| Engine fixtures   | `cargo test -p fileverge-engine --test fixtures` | End-to-end comparisons of real temporary folders, with every expected status spelled out      |
| App               | `cargo test -p fileverge`                        | Settings, the SQLite history store, refusing to write reports into compared folders           |
| Interface         | `pnpm typecheck`, `pnpm lint`                    | Strict TypeScript, type-aware lint rules                                                      |

CI runs all of them on Windows and Linux for every push.

### Edge cases (PRD §16)

| Case                                                       | Covered by                                                                                                                         |
| ---------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Empty files, empty folders                                 | `classifies_the_standard_fixture`                                                                                                  |
| Very large files                                           | Stress run below (two 1 GB files per side); hashing streams in 256 KiB chunks (`hash.rs`)                                          |
| Deeply nested folders, paths over 260 characters           | `deeply_nested_paths_beyond_the_old_windows_limit_are_compared` (compare and inspect)                                              |
| Same name in different folders                             | `classifies_the_standard_fixture` (`dup/a`, `dup/b`)                                                                               |
| Unicode names                                              | `classifies_the_standard_fixture`; names that are not valid Unicode: `names_that_are_not_valid_unicode_are_still_compared` (Linux) |
| Names differing only in letter case                        | `case_insensitive_policy_matches_names_differing_only_in_case`, matching unit tests                                                |
| Permission denied                                          | `unreadable_files_and_folders_are_unable_to_compare` (Linux), `a_file_locked_by_another_program_is_unable_to_compare` (Windows)    |
| Broken links, links leading outside the folder, link loops | `symbolic_links_are_reported_and_never_followed`, `broken_links_and_links_leaving_the_folder_are_skipped`                          |
| Files deleted during the comparison                        | `a_file_deleted_after_scanning_is_unable_to_compare`                                                                               |
| Files modified during hashing                              | `a_file_that_changes_after_scanning_is_never_verified`, hash unit tests                                                            |
| Special entries (FIFOs, devices)                           | `special_entries_are_skipped_without_being_read` (Linux)                                                                           |
| Timestamp precision                                        | `same_content_with_different_modification_times_is_identical_with_a_note` (two-second tolerance)                                   |
| Cancellation during scanning / hashing                     | `cancelling_during_scanning_reports_nothing_as_compared`, `cancelling_during_hashing_leaves_unchecked_files_unverified`            |
| Unavailable paths                                          | `rejects_invalid_selections`                                                                                                       |
| Nothing is ever written to either location                 | `comparison_never_modifies_either_location`, `inspection_never_modifies_either_file`                                               |
| Network drives, external drives                            | By hand; see below                                                                                                                 |

The symbolic-link tests need Developer Mode (or administrator rights) on Windows and report that they
skipped themselves otherwise.

## Large-folder stress run

`crates/engine/examples/stress.rs` builds two large folders with known differences and times every
stage:

```sh
cargo run --release -p fileverge-engine --example stress -- <left-dir> <right-dir> [small-files] [large-mb]
```

Results on 2026-12-01. Windows 11, Intel Core i5-13500H, 24 GB RAM, NVMe SSD. The left folder was on
`C:` and the right on `D:` (two NTFS partitions of the same drive). 100,000 small files of 1–8 KB in
nested folders plus two 1 GB files per side; 801 files differ, 400 are missing on the right, and 50
plus one folder exist only on the right. Four files were verified at once.

| Measure                                    | Result                                   |
| ------------------------------------------ | ---------------------------------------- |
| Results                                    | 100,053; every expected difference found |
| Scanning and pairing both sides            | 0.34 s                                   |
| Verification (4,973 MB hashed)             | 3.99 s, about 1,250 MB/s                 |
| Whole comparison                           | 4.33 s                                   |
| Peak memory (working set)                  | 208 MB                                   |
| Cancel while scanning → comparison returns | 1 ms                                     |
| Cancel while hashing → comparison returns  | 21 ms                                    |
| Filter, search or sort all results         | 1–14 ms                                  |
| CSV report                                 | 25 MB, 63 ms                             |
| HTML report                                | 36 MB, 147 ms                            |
| Results stored in history                  | 38 MB, 41 ms to serialise                |

The files had just been written, so they were read from the operating system's cache: these
numbers show Fileverge's own costs, not disk speed. On a hard disk or a USB drive, verification is
bounded by the drive. History keeps each comparison's results, about 400 bytes per result; with
the default of 25 comparisons of this size, that would be under 1 GB, and the History screen shows
the space used.

## By hand, before each release

These need hardware or setups CI does not have.

- **External drives.** Compare a folder on an internal drive with its copy on a USB drive formatted
  FAT32 or exFAT. Expected: identical files are Identical, and modification times within two
  seconds are not noted. Unplug the drive during verification: the files being read become Unable
  to compare ("disappeared during the comparison") and the app stays responsive.
- **Network drives.** Compare a mapped network folder (Windows) or an SMB/NFS mount (Linux) with a
  local copy. Disconnect the network during verification: same expectation as unplugging a drive.
- **Hard disk.** Run the stress example against a hard disk and confirm cancelling still returns
  within a second.
- **Installers.** Install, start, compare, export both report formats, reopen from history, and
  uninstall, on Windows 10 and 11 (NSIS installer), Ubuntu 22.04 and 24.04 (`.deb` and AppImage).
- **Updates.** With the previous release installed and update checks allowed, publish the new one.
  Start the previous release: the notice offers the new version, and Install and restart installs
  it in place and restarts, with settings and history kept. Do this on Windows, with the AppImage and
  with the `.deb` (which asks for the system password). The interface itself is checked with a debug
  build and a local `latest.json` (`FILEVERGE_UPDATE_ENDPOINT`, debug builds only).
- **Themes and window sizes.** Light, dark and system themes; the smallest window (760 × 520) and a
  maximised one, on each screen.
- **Keyboard only.** Choose locations, start, cancel, filter, open a file, export and return using
  only the keyboard (shortcuts are listed in Settings).
