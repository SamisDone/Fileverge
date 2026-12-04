# Auto-updater Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fileverge asks once whether to check for new versions, checks at start when allowed, and
installs a signed update with one click.

**Architecture:** Tauri's updater plugin runs entirely in Rust behind four new commands in a new
`updates.rs`. The web view gets no new permissions and its CSP is unchanged. A `useUpdates` hook
holds the update state, an `UpdateNotice` under the header shows the question and the
"available" notice, and Settings gains an Updates section. Releases gain signed updater artifacts
and a `latest.json`, made by `tauri-action` from a minisign key held in GitHub secrets.

**Tech Stack:** Tauri 2.13, `tauri-plugin-updater` 2.14.1, Rust, React 19, TypeScript, ts-rs,
GitHub Actions with `tauri-action@v0`.

**Spec:** `docs/superpowers/specs/2026-12-04-auto-updater-design.md`

## Global Constraints

- Work on `main`, and commit after each task. Push with
  `GIT_TERMINAL_PROMPT=0 git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push origin main`
  (plain `git push` hangs). No Claude co-author trailer.
- `tauri-plugin-updater = "2.14.1"`. Do not add `@tauri-apps/plugin-updater` or any updater or
  process permission to `src-tauri/capabilities/default.json`. The window CSP in `tauri.conf.json`
  stays exactly as it is.
- Endpoint: `https://github.com/SamisDone/Fileverge/releases/latest/download/latest.json`.
- Release page URL: `https://github.com/SamisDone/Fileverge/releases/tag/v{version}`.
- Nothing installs without a click, and nothing goes online before `updateChecks === true` or a
  press of Check now.
- After every task, these must pass: `cargo fmt --all --check`,
  `cargo clippy -p fileverge --all-targets -- -D warnings`, `cargo test -p fileverge`,
  `pnpm typecheck`, `pnpm lint`, `pnpm format:check`.
- Regenerate TypeScript bindings with `pnpm bindings` whenever a `#[ts(export)]` type changes, and
  commit `src/bindings` with it.
- Copy is in sentence case, plain, and follows the existing voice.

## Review Focus

1. **Offline at start.** The automatic check fails, and nothing is shown: no notice, no error.
   Check now, pressed while offline, shows a readable error in Settings. (Task 4, step 6.)
2. **A bad or tampered download.** The signature check fails, so nothing is installed. The notice
   says the update could not be installed and offers **Download**, which opens the release page.
   (Task 4, step 6.)
3. **Comparing while an update installs.** Install is disabled while a comparison runs. While an
   install runs, starting a comparison is disabled too, because Windows quits Fileverge to run
   the installer. (Task 4, steps 3 and 6.)
4. **Pressing Install twice.** The second press does nothing, because the button is disabled while
   installing and the backend holds one pending update. (Task 3, step 1; Task 4, step 3.)
5. **Later, then Check now.** Later hides the notice for this start. Check now in Settings shows
   it again if the version is still newer. (Task 4, step 6.)

---

### Task 1: The `updateChecks` setting

**Files:**

- Modify: `src-tauri/src/settings.rs:39-67` (struct, default, tests)
- Generated: `src/bindings/Settings.ts`

**Interfaces:**

- Produces: `Settings.update_checks: Option<bool>`. In TypeScript this is
  `updateChecks: boolean | null`, where `null` means not asked yet.

- [ ] **Step 1: Write the failing tests** in `settings.rs`'s `tests` module

```rust
#[test]
fn stores_from_before_updates_have_not_been_asked() {
    let stored: Settings = serde_json::from_str(r#"{ "theme": "dark" }"#).unwrap();
    assert_eq!(stored.update_checks, None);
}

#[test]
fn an_answer_about_updates_is_kept() {
    let stored: Settings = serde_json::from_str(r#"{ "updateChecks": false }"#).unwrap();
    assert_eq!(stored.update_checks, Some(false));
    assert_eq!(Settings::default().update_checks, None);
}
```

- [ ] **Step 2: Run them and see them fail**
      Run: `cargo test -p fileverge settings::`. Expected: a compile error, because there's no
      field `update_checks`.

- [ ] **Step 3: Add the field** with the doc comment
      `/// Whether to check for a new version at start; None until the user has been asked.`,
      default `None`. `normalized()` leaves it alone.

- [ ] **Step 4: Run the tests and see them pass**, then run `pnpm bindings`. Expected:
      `src/bindings/Settings.ts` gains `updateChecks: boolean | null`.

- [ ] **Step 5: Commit**: `Settings: remember the answer about update checks`

### Task 2: Signing key and release workflow

**Files:**

- Modify: `src-tauri/tauri.conf.json`, `.github/workflows/release.yml`
- Outside the repo: `~/.tauri/fileverge-updater.key`, `~/.tauri/fileverge-updater.key.pub`,
  `~/.tauri/fileverge-updater.password.txt`

**Interfaces:**

- Produces: the updater config the plugin reads (`plugins.updater.pubkey`, `endpoints`,
  `windows.installMode`), and the secrets `TAURI_SIGNING_PRIVATE_KEY` and
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

- [ ] **Step 1: Generate the key pair** with a random password (32 bytes from Python's
      `secrets.token_urlsafe`), written to `~/.tauri/fileverge-updater.password.txt`:
      `pnpm tauri signer generate --ci -w ~/.tauri/fileverge-updater.key -p "$(cat ~/.tauri/fileverge-updater.password.txt)"`.
      Expected: the `.key` and `.key.pub` files exist. Never print or commit the private key or
      the password.

- [ ] **Step 2: Store the secrets** by reading them from stdin, so they never appear in a command
      line: `gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.tauri/fileverge-updater.key`, and the
      same for `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` from the password file. Check with
      `gh secret list`, which should list both.

- [ ] **Step 3: Configure the updater** in `tauri.conf.json`. Set
      `"bundle.createUpdaterArtifacts": true`, and add
      `"plugins": { "updater": { "pubkey": "<the whole .key.pub file>", "endpoints": ["<endpoint>"], "windows": { "installMode": "passive" } } }`.

- [ ] **Step 4: Pass the secrets to both build steps** in `release.yml` ("Build and attach to a
      draft release" and "Build only"), as `env` entries from `secrets.*`, because
      `createUpdaterArtifacts` makes an unsigned build fail. Add a comment saying so. Append
      `Fileverge 0.1.0 has no updater: install this version by hand once.` to `releaseBody`.

- [ ] **Step 5: Verify the build** with `gh workflow run release.yml --ref main`, then
      `gh run watch`. Expected: success, and the artifacts include `.sig` files next to the
      `.exe`, `.AppImage` and `.deb`.

- [ ] **Step 6: Commit**: `Release: sign updates and publish latest.json`. Tell the user to move
      the key file and the password into a password manager, and to delete the password file
      afterwards.

### Task 3: Update commands

**Files:**

- Create: `src-tauri/src/updates.rs`
- Modify: `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`
  (`CommandError`), `src/lib/describe.ts:77-96`, `src/lib/api.ts`
- Generated: `src/bindings/UpdateInfo.ts`, `src/bindings/CommandError.ts`

**Interfaces:**

- Consumes: the updater config from Task 2.
- Produces (Rust):
  - `#[derive(Serialize, TS)] #[serde(rename_all = "camelCase")] #[ts(export)] pub struct UpdateInfo { version: String, notes: Option<String> }`
  - `pub struct PendingUpdate(Mutex<Option<tauri_plugin_updater::Update>>)`, managed state.
  - `pub fn release_page(version: &str) -> String`
  - `#[tauri::command] async fn app_version(app: AppHandle) -> String`
  - `#[tauri::command] async fn check_for_update(app, pending) -> Result<Option<UpdateInfo>, CommandError>`
  - `#[tauri::command] async fn install_update(app, pending) -> Result<(), CommandError>`
  - `#[tauri::command] async fn open_release_page(version: String) -> Result<(), CommandError>`
  - `CommandError::Update { message: String }`
- Produces (TypeScript, in `api.ts`): `appVersion(): Promise<string>`,
  `checkForUpdate(): Promise<UpdateInfo | null>`, `installUpdate(): Promise<null>`,
  `openReleasePage(version: string): Promise<null>`.

- [ ] **Step 1: Write the failing tests** in `updates.rs`

```rust
#[test]
fn the_release_page_is_the_tag_of_the_version() {
    assert_eq!(release_page("0.2.1"), "https://github.com/SamisDone/Fileverge/releases/tag/v0.2.1");
}

#[test]
fn installing_without_a_checked_update_is_refused() {
    let pending = PendingUpdate::default();
    assert!(pending.take().is_none());
}
```

`PendingUpdate::take(&self) -> Option<Update>` takes the update out. Because of that, a second
`install_update` finds nothing and returns `CommandError::Update { message: "There is no update to install. Check again." }`.

- [ ] **Step 2: Run them and see them fail** with `cargo test -p fileverge updates::`.

- [ ] **Step 3: Implement `updates.rs`**
  - `check_for_update` builds the updater with `app.updater_builder()`. In debug builds only
    (`#[cfg(debug_assertions)]`), if the environment variable `FILEVERGE_UPDATE_ENDPOINT` is set,
    it replaces the endpoints, so the flow can be tested against a local `latest.json`.
    `check()` errors map to `CommandError::Update` with the error's text. A found update is stored
    in `PendingUpdate` and returned as `UpdateInfo`, where `notes` is the update's `body`.
  - `install_update` takes the pending update and calls `download_and_install` with no-op
    progress callbacks. On success it calls `app.restart()`. On Windows the installer has already
    quit Fileverge and restarts it, and on Linux the restart is needed.
  - `open_release_page` opens `release_page(&version)` with `tauri_plugin_opener::open_url`, like
    `reveal_entry` does, and maps failures to `CommandError::System`.
  - Add `tauri-plugin-updater = "2.14.1"`, register
    `tauri_plugin_updater::Builder::new().build()`, `.manage(PendingUpdate::default())` and the
    four commands in `lib.rs`.
  - In `describe.ts`, add `case "update": return commandError.message;`.

- [ ] **Step 4: Run all checks**. Expected: the Global Constraints list passes, and
      `pnpm bindings` produces `UpdateInfo.ts`.

- [ ] **Step 5: Commit**: `Updates: check and install from Rust commands`

### Task 4: The question, the notice and Settings → Updates

**Files:**

- Create: `src/lib/useUpdates.ts`, `src/components/UpdateNotice.tsx`
- Modify: `src/App.tsx`, `src/components/SettingsScreen.tsx`

**Interfaces:**

- Consumes: `api.ts` from Task 3, and `settings.updateChecks` and `update` from `useSettings`.
- Produces:
  `useUpdates(updateChecks: boolean | null): { state: UpdateState; checkNow(): Promise<string | null>; install(): void; later(): void }`,
  where
  `UpdateState = { kind: "none" } | { kind: "available"; info: UpdateInfo } | { kind: "installing"; info: UpdateInfo } | { kind: "failed"; info: UpdateInfo; message: string }`.
  `checkNow` resolves with an error message, with `"You have the latest version."`, or with
  `null` when an update was found and the notice is showing.

- [ ] **Step 1: Write `useUpdates`**. When `updateChecks` first becomes `true`, at start or when
      the question is answered yes, it checks once. A failure leaves the state `none`. `checkNow()` works whatever `updateChecks` is, because pressing it is consent. `later()`
      sets `none` until the next start. `install()` does nothing unless the state is `available`
      or `failed`. It sets `installing`, and a rejection sets `failed` with `describeError`.

- [ ] **Step 2: Write `UpdateNotice`**, one line under the header in the panel style, using the
      existing type scale and button classes. It never moves the layout of the screen below it
      except by its own fixed height. Copy:
  - Question (`updateChecks === null`, on the New comparison screen only): "Fileverge can check
    for a new version when it starts. It sends nothing about you or your files." Buttons:
    **Check for updates** (`update({ updateChecks: true })`) and **Don't check**
    (`update({ updateChecks: false })`). No close button.
  - Available: "Fileverge {version} is available." Buttons: **What's new**
    (`openReleasePage`), **Install and restart**, **Later**. While a comparison runs, Install is
    disabled with the title "Available when the comparison has finished".
  - Installing: "Installing Fileverge {version}…", with every button disabled.
  - Failed: "Fileverge {version} could not be installed: {message}". Buttons: **Download**
    (`openReleasePage`) and **Later**.

- [ ] **Step 3: Wire it into `App.tsx`**. Render `UpdateNotice` between the header and the
      screens. Pass `busy={running || state.kind === "installing"}` to `NewComparison`, and do the
      same for History's re-run.

- [ ] **Step 4: Add the Updates section to `SettingsScreen`**, after Reports and before Keyboard
      shortcuts. Use the same `Row` and checkbox pattern as "Identical files":
  - Label "Automatic check", checkbox "Check for updates when Fileverge starts", checked when
    `updateChecks === true`, with the hint "Asks GitHub for one small file. Nothing about you or
    your files is sent."
  - Label "Version": "Fileverge {appVersion}", a **Check now** button, and the message returned by
    `checkNow` shown beside it in the same height, so nothing jumps.

- [ ] **Step 5: Run the checks**: `pnpm typecheck`, `pnpm lint`, `pnpm format:check`.

- [ ] **Step 6: Test by hand** with `pnpm tauri dev`. Serve a local `latest.json` (version
      `9.9.9`, platform keys `windows-x86_64` and `linux-x86_64`, any URL) with
      `python -m http.server`, and set
      `FILEVERGE_UPDATE_ENDPOINT=http://localhost:8000/latest.json`. Then confirm each of these:
  - (a) A fresh store shows the question, and answering hides it for good, including after a
    restart.
  - (b) With "yes", the notice appears at start.
  - (c) Install is disabled during a comparison.
  - (d) Install with a wrong signature shows the Failed notice with Download, and nothing is
    installed. (A dev build can't install anyway, so this tests the Failed notice. The real
    install is tested in Task 5's by-hand step.)
  - (e) With the server stopped, the start-up check shows nothing, and Check now shows an error.
  - (f) Later, then Check now, shows the notice again.
  - (g) Pressing Install quickly twice does nothing extra.
  - (h) With the server serving the current version, Check now says "You have the latest
    version."

- [ ] **Step 7: Commit**: `Updates: ask once, offer new versions, Settings → Updates`

### Task 5: Copy, docs and 0.2.0

**Files:**

- Modify: `README.md` (Privacy and safety, install file names), `site/index.html:197,332,335,359`,
  `SECURITY.md`, `docs/testing.md` (by-hand list), `CHANGELOG.md`, and the version in
  `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and
  `crates/engine/Cargo.toml`.

- [ ] **Step 1: Rewrite the promise** everywhere it appears. The new promise: Fileverge goes
      online only to check for a new version, and only if you allowed it or pressed Check now.
      The check asks GitHub for one small file and sends nothing about you or your files. The
      README's "no update checks" and the site's "It works offline" and "Fileverge itself never
      goes online" become this.
  - SECURITY.md: drop "there is no automatic update". "Fileverge making a network connection"
    becomes "Fileverge making any network connection other than the update check, or making that
    one without permission". Add "an update installed without a valid signature".
  - The site's "To update…" lines become: "Fileverge offers new versions itself if you allow it.
    You can also install the new version over the old one."

- [ ] **Step 2: Add the update flow** to the by-hand list in `docs/testing.md`: install the
      previous release, publish the new one, and confirm the notice and the in-place install on
      Windows, the AppImage and the `.deb`.

- [ ] **Step 3: Write the 0.2.0 entry** in the CHANGELOG, in the existing style, under an
      "Updates" heading. Note that 0.1.0 has no updater. Bump every version listed above to
      `0.2.0`, and update the README's installer file names. Then run `cargo check` so
      `Cargo.lock` follows.

- [ ] **Step 4: Run all the checks**, then commit: `Release 0.2.0: updates, with permission`.
      Push. Then **stop**: tagging `v0.2.0` and publishing the draft are for the user to decide.
      When they tag it, check that the draft's `latest.json` lists `windows-x86_64`,
      `linux-x86_64` and a `.deb` entry, each with a signature.
