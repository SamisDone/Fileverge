//! New versions (spec: docs/superpowers/specs/2026-12-04-auto-updater-design.md). Checking and
//! installing happen here, so the web view needs no network access or updater permission.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};
use ts_rs::TS;

use crate::commands::{CommandError, blocking};

const RELEASES: &str = "https://github.com/SamisDone/Fileverge/releases";
/// A connection, or a check or download that stops sending data, fails after this long, so the
/// notice never stays on "Installing…" forever. A slow download that keeps moving is not cut off.
const STALL_TIMEOUT: Duration = Duration::from_secs(30);

/// A newer version than the one running.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UpdateInfo {
    pub version: String,
    /// The release notes, if the release has any.
    pub notes: Option<String>,
}

/// The update found by the last check, kept so installing installs exactly what was offered.
#[derive(Default)]
pub struct PendingUpdate(Mutex<Option<Update>>);

impl PendingUpdate {
    fn set(&self, update: Option<Update>) {
        *self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = update;
    }

    /// Takes the update out, so a second install of the same check finds nothing.
    fn take(&self) -> Option<Update> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
    }
}

pub fn release_page(version: &str) -> String {
    format!("{RELEASES}/tag/v{version}")
}

fn update_error(error: impl ToString) -> CommandError {
    CommandError::Update { message: error.to_string() }
}

/// Why a check failed. Not reaching GitHub is the usual reason, and the updater's wording for it
/// names the request.
fn check_error(error: Error) -> CommandError {
    match error {
        // An answer that isn't update information: a Wi-Fi sign-in page, a missing release file, or a
        // release without this platform.
        Error::Reqwest(ref e) if e.is_decode() => unreadable_answer(),
        Error::ReleaseNotFound | Error::TargetNotFound(_) | Error::TargetsNotFound(_) | Error::Serialization(_) => {
            unreadable_answer()
        }
        Error::Reqwest(_) | Error::Network(_) => {
            update_error("GitHub could not be reached. Check the internet connection and try again.")
        }
        other => update_error(other),
    }
}

fn unreadable_answer() -> CommandError {
    update_error("Fileverge could not read the update information from GitHub. Try again later.")
}

/// Why an install failed. A download whose signature doesn't check out is never installed, and
/// the updater's wording for that is meant for developers.
fn install_error(error: Error) -> CommandError {
    match error {
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => update_error("The download could not be verified, so nothing was installed."),
        Error::Reqwest(_) | Error::Network(_) => {
            update_error("The download did not finish. Check the internet connection and try again.")
        }
        other => update_error(other),
    }
}

#[tauri::command]
pub fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Asks the release endpoint for a newer version. Goes online, so the interface calls it only
/// when the user has allowed checks or pressed Check now.
#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
) -> Result<Option<UpdateInfo>, CommandError> {
    // Not `UpdaterBuilder::timeout`: it would also limit the whole download.
    #[allow(unused_mut)]
    let mut builder = app
        .updater_builder()
        .configure_client(|client| client.connect_timeout(STALL_TIMEOUT).read_timeout(STALL_TIMEOUT));
    // Debug builds only: test the flow against a local latest.json.
    #[cfg(debug_assertions)]
    if let Ok(endpoint) = std::env::var("FILEVERGE_UPDATE_ENDPOINT") {
        let url = tauri::Url::parse(&endpoint).map_err(update_error)?;
        builder = builder.endpoints(vec![url]).map_err(update_error)?;
    }
    let update = builder.build().map_err(update_error)?.check().await.map_err(check_error)?;
    let info = update.as_ref().map(|u| UpdateInfo { version: u.version.clone(), notes: u.body.clone() });
    pending.set(update);
    Ok(info)
}

/// Downloads the update found by the last check, verifies its signature, installs it and
/// restarts. On Windows the installer quits Fileverge itself and starts it again.
#[tauri::command]
pub async fn install_update(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<(), CommandError> {
    let update = pending.take().ok_or_else(|| update_error("There is no update to install. Check again."))?;
    update.download_and_install(|_, _| {}, || {}).await.map_err(install_error)?;
    app.restart()
}

/// Opens the release page of `version` in the browser.
#[tauri::command]
pub async fn open_release_page(version: String) -> Result<(), CommandError> {
    let url = release_page(&version);
    blocking(move || tauri_plugin_opener::open_url(url, None::<&str>))
        .await?
        .map_err(|e| CommandError::System { message: e.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_release_page_is_the_tag_of_the_version() {
        assert_eq!(release_page("0.2.1"), "https://github.com/SamisDone/Fileverge/releases/tag/v0.2.1");
    }

    #[test]
    fn a_download_that_fails_verification_says_so_plainly() {
        for error in [Error::SignatureUtf8("x".into()), Error::MissingSignedVersion] {
            let CommandError::Update { message } = install_error(error) else { panic!("not an update error") };
            assert_eq!(message, "The download could not be verified, so nothing was installed.");
        }
    }

    #[test]
    fn a_download_that_does_not_finish_says_so_plainly() {
        let CommandError::Update { message } = install_error(Error::Network("timed out".into())) else {
            panic!("not an update error")
        };
        assert_eq!(message, "The download did not finish. Check the internet connection and try again.");
    }

    #[test]
    fn other_install_failures_keep_their_reason() {
        let CommandError::Update { message } = install_error(Error::DebInstallFailed) else {
            panic!("not an update error")
        };
        assert_eq!(message, "Failed to install .deb package");
    }

    #[test]
    fn a_check_that_cannot_reach_github_says_so_plainly() {
        let CommandError::Update { message } = check_error(Error::Network("connection refused".into())) else {
            panic!("not an update error")
        };
        assert_eq!(message, "GitHub could not be reached. Check the internet connection and try again.");
    }

    #[test]
    fn an_answer_that_is_not_update_information_says_so_plainly() {
        // For example a Wi-Fi sign-in page served instead of latest.json.
        let page = reqwest::Response::from(http::Response::new("<html>Sign in to the network</html>"));
        let not_json = tauri::async_runtime::block_on(page.json::<serde_json::Value>()).unwrap_err();
        for error in
            [Error::Reqwest(not_json), Error::ReleaseNotFound, Error::TargetsNotFound(vec!["windows-x86_64".into()])]
        {
            let CommandError::Update { message } = check_error(error) else { panic!("not an update error") };
            assert_eq!(message, "Fileverge could not read the update information from GitHub. Try again later.");
        }
    }

    #[test]
    fn other_check_failures_keep_their_reason() {
        let CommandError::Update { message } = check_error(Error::EmptyEndpoints) else {
            panic!("not an update error")
        };
        assert_eq!(message, "Updater does not have any endpoints set.");
    }

    #[test]
    fn installing_without_a_checked_update_is_refused() {
        let pending = PendingUpdate::default();
        assert!(pending.take().is_none());
    }
}
