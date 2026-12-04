# Auto-updater design

2026-12-04. Approved approach: ask once on first launch.

## Why

People who install Fileverge never hear about fixes: there is no update check, and nobody watches
GitHub releases for a utility they use now and then. Fileverge should tell them when a new version
exists and install it with one click, without giving up what it is known for: local, offline unless
you allow it, and never doing anything behind your back.

## Goals

- With the user's permission, Fileverge checks for a new version when it starts and offers to
  install it.
- The first time Fileverge starts (including the first start after updating from 0.1.0), it asks
  once whether to check automatically. The answer can be changed in Settings at any time.
- Installing is one click, verified against a signature, and keeps settings and history.

## Non-goals

- Windows code signing (a separate job; SmartScreen warnings are unaffected).
- Beta channels, delta updates, scheduled background checks while the app is open.
- Updating 0.1.0 automatically: it has no updater, so 0.1.0 users install the next version by hand
  once. Release notes say so.

## Anti-goals (a failure even if it works)

- Installing anything without a click.
- Going online before the user has said yes, except when they press "Check now".
- Sending anything about the user or their files. The check is one HTTPS request for one file.
- Giving the web view network access or updater permissions. Like the file system and the
  clipboard, the network stays behind Rust commands, and the window CSP does not change.
- Interrupting or restarting during a comparison.
- Asking more than once, or nagging about a version the user put off.

## Approaches

| Approach                                | Trade-off                                                     |
| --------------------------------------- | ------------------------------------------------------------- |
| Manual only ("Check for updates")       | Keeps the offline promise almost as is; few people ever click |
| **Ask once on first launch** (chosen)   | Goes online only with consent; reaches most people            |
| On by default, with a switch to opt out | Reaches the most people; quietly breaks the offline promise   |

Chosen by the user on 2026-12-04, because offline and read-only are Fileverge's identity.

## Design

### Release side

- Use Tauri's updater (`tauri-plugin-updater`) with `bundle.createUpdaterArtifacts: true`. Updates
  are signed with a minisign key pair made with `pnpm tauri signer generate`, separate from Windows
  code signing.
- The public key goes in `tauri.conf.json` (`plugins.updater.pubkey`). The private key and its
  password become the GitHub secrets `TAURI_SIGNING_PRIVATE_KEY` and
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, passed to `tauri-action` in `release.yml`. The key file is
  kept outside the repo, and the owner keeps a backup outside GitHub: if it is lost, installed
  copies can never update again.
- Endpoint: `https://github.com/SamisDone/Fileverge/releases/latest/download/latest.json`.
  `tauri-action` uploads `latest.json` to the draft. Releases are still published by hand, and the
  updater only sees published ones, so a draft is never offered.
- The checksums job keeps working. It also lists `latest.json` and the `.sig` files, which is fine.
- Windows installs in passive mode (a progress window, no clicks). The AppImage is replaced in
  place and Fileverge restarts.

### App side

- **Setting.** `Settings.update_checks: Option<bool>`. `None` means not asked yet, so stores from
  0.1.0 (where the field is missing) are asked once. A Rust unit test covers the missing field.
- **Commands.** `check_for_update` returns the new version and its notes, or nothing.
  `install_update` downloads, verifies, installs and restarts. Neither gives the web view a
  permission. `tauri-plugin-process` is added only if the restart needs it.
- **The question.** A one-line notice under the header on the New comparison screen. It does not
  block anything: "Fileverge can check for a new version when it starts. It sends nothing about you
  or your files." Two buttons: **Check for updates** (stores `true` and checks now) and
  **Don't check** (stores `false`). There is no close button, so the question stays until
  answered.
- **The check.** If the setting is `true`, check once, shortly after start. A failed check, for
  example when offline, says nothing.
- **When a version is found.** A notice under the header: "Fileverge 0.2.1 is available." Three
  buttons: **What's new** (opens the release page through Rust, like "show in folder"),
  **Install and restart** (disabled while a comparison runs, with a tooltip saying why) and
  **Later** (hides it until the next start).
- **Settings → Updates.** A checkbox, "Check for updates when Fileverge starts", the current
  version, and a **Check now** button. Check now works even with the checkbox off, because pressing
  it is consent, and unlike the start-up check it reports failures and "You have the latest
  version".

### Copy that changes

The README (Privacy and safety), the site ("No account, no server, no telemetry. It works offline."
and "Fileverge itself never goes online"), and SECURITY.md (a network connection counts as a
vulnerability). The new promise: Fileverge goes online only to check for a new version, and only if
you allowed it or pressed Check now. The check asks GitHub for one small file and sends nothing
about you or your files. SECURITY.md's list then counts any other network connection. The site's
"To update, install the new version over the old one" becomes "Fileverge offers new versions
itself if you allow it; you can also install over the old one".

### Release

This ships as 0.2.0 with a CHANGELOG entry. Its release notes tell 0.1.0 users to install it by hand
once.

## Left to the builder

- **.deb packages.** Whether the updater can install a `.deb` in place with the pinned plugin
  version. If it can't, a `.deb` install still checks and shows the notice, but its button reads
  **Download** and opens the release page. (My call.)
- **Exact wording and placement** of the notices, within the existing header and type scale.
- **Testing the install path before a real release.** A debug build that reads a local
  `latest.json` (the updater builder accepts other endpoints), on Windows and with the AppImage.
  Add the update flow to the by-hand list in `docs/testing.md`.
