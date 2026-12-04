//! New versions (spec: docs/superpowers/specs/2026-12-04-auto-updater-design.md). Checking and
//! installing happen here, so the web view needs no network access or updater permission.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};
use ts_rs::TS;

use crate::commands::{CommandError, blocking};

const RELEASES: &str = "https://github.com/SamisDone/Fileverge/releases";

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
    #[allow(unused_mut)]
    let mut builder = app.updater_builder();
    // Debug builds only: test the flow against a local latest.json.
    #[cfg(debug_assertions)]
    if let Ok(endpoint) = std::env::var("FILEVERGE_UPDATE_ENDPOINT") {
        let url = tauri::Url::parse(&endpoint).map_err(update_error)?;
        builder = builder.endpoints(vec![url]).map_err(update_error)?;
    }
    let update = builder.build().map_err(update_error)?.check().await.map_err(update_error)?;
    let info = update.as_ref().map(|u| UpdateInfo { version: u.version.clone(), notes: u.body.clone() });
    pending.set(update);
    Ok(info)
}

/// Downloads the update found by the last check, verifies its signature, installs it and
/// restarts. On Windows the installer quits Fileverge itself and starts it again.
#[tauri::command]
pub async fn install_update(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<(), CommandError> {
    let update = pending.take().ok_or_else(|| update_error("There is no update to install. Check again."))?;
    update.download_and_install(|_, _| {}, || {}).await.map_err(update_error)?;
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
    fn installing_without_a_checked_update_is_refused() {
        let pending = PendingUpdate::default();
        assert!(pending.take().is_none());
    }
}
