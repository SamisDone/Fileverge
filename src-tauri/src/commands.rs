//! Tauri command handlers. They validate input, hand work to the engine and shape responses;
//! no comparison logic lives here.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fileverge_engine::{
    CancelToken, CompareOptions, ComparisonReport, ComparisonType, InspectError, Inspection, Outcome, Progress,
    ReportContext, ResultQuery, ResultRecord, SelectionError, Side, StatusCounts, Summary, Verdict,
};
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use ts_rs::TS;

use crate::comparisons::{Comparisons, CurrentInspection, Finished, Lookup};
use crate::settings::Settings;
use crate::store::Store;

/// Progress events are sent at most this often; the engine reports far more frequently.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(80);
const MAX_PAGE_SIZE: u32 = 1000;

#[derive(Debug, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum CommandError {
    Selection {
        error: SelectionError,
    },
    UnknownComparison,
    StillRunning,
    /// The result has no entry on the requested side.
    NoEntry,
    /// The files of a result could not be inspected.
    Inspect {
        error: InspectError,
    },
    /// Settings or history could not be read or written.
    Storage {
        message: String,
    },
    /// Saving a report there would add a file to a compared folder.
    ReportInsideComparedFolder {
        side: Side,
    },
    /// A new version could not be checked for or installed.
    Update {
        message: String,
    },
    /// The operating system refused an action (opening a folder, using the clipboard, writing a file).
    System {
        message: String,
    },
    Internal {
        message: String,
    },
}

impl From<SelectionError> for CommandError {
    fn from(error: SelectionError) -> Self {
        Self::Selection { error }
    }
}

fn storage(message: String) -> CommandError {
    CommandError::Storage { message }
}

/// Everything about a comparison except its results: what the workspace header, the summary and the
/// history list show.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ComparisonInfo {
    pub id: String,
    pub title: String,
    pub comparison_type: ComparisonType,
    pub left_root: String,
    pub right_root: String,
    pub options: CompareOptions,
    #[ts(type = "number")]
    pub started_at_ms: i64,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub outcome: Outcome,
    pub summary: Summary,
    pub verdict: Verdict,
    pub record_count: u32,
}

impl ComparisonInfo {
    fn new(id: &str, report: &ComparisonReport, record_count: u32) -> Self {
        Self {
            id: id.to_owned(),
            title: report.title(),
            comparison_type: report.comparison_type,
            left_root: report.left_root.clone(),
            right_root: report.right_root.clone(),
            options: report.options.clone(),
            started_at_ms: report.started_at_ms,
            duration_ms: report.duration_ms,
            outcome: report.outcome.clone(),
            summary: report.summary.clone(),
            verdict: report.verdict(),
            record_count,
        }
    }

    fn of(id: &str, report: &ComparisonReport) -> Self {
        Self::new(id, report, u32::try_from(report.records.len()).unwrap_or(u32::MAX))
    }
}

#[derive(Clone, Serialize, TS)]
#[serde(tag = "event", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ComparisonEvent {
    Progress {
        progress: Progress,
    },
    Finished {
        info: Box<ComparisonInfo>,
    },
    /// The results are on screen but could not be added to history.
    NotSaved {
        message: String,
    },
    /// A selected location changed between validation and the start of scanning.
    Rejected {
        error: SelectionError,
    },
}

/// One displayed result. `index` identifies the record within its comparison.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResultRow {
    pub index: u32,
    pub record: ResultRecord,
    /// The record's reason and notes as sentences, the same ones reports use.
    pub reason_text: String,
    pub note_texts: Vec<String>,
    /// Full paths of the entries, where present.
    pub left_path: Option<String>,
    pub right_path: Option<String>,
    /// Two files with differing content, which `inspect_entry` can explain.
    pub inspectable: bool,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResultPage {
    /// Results matching the query.
    pub total: u32,
    /// Per-status counts matching the search, regardless of the status filter.
    pub counts: StatusCounts,
    pub rows: Vec<ResultRow>,
}

pub(crate) async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| CommandError::Internal { message: e.to_string() })
}

/// Reports whether a single location is a file or a folder (used while the user is still choosing).
#[tauri::command]
pub async fn inspect_location(side: Side, path: String) -> Result<ComparisonType, CommandError> {
    Ok(blocking(move || fileverge_engine::inspect_location(side, &PathBuf::from(path))).await??)
}

#[tauri::command]
pub async fn validate_selection(left: String, right: String) -> Result<ComparisonType, CommandError> {
    let check = move || fileverge_engine::validate_selection(&PathBuf::from(left), &PathBuf::from(right));
    Ok(blocking(check).await??)
}

/// Validates the selection, then runs the comparison on its own thread and saves it to history when
/// it ends. Returns the comparison id, which is also its id in history.
#[tauri::command]
pub async fn start_comparison(
    comparisons: State<'_, Comparisons>,
    store: State<'_, Store>,
    left: String,
    right: String,
    mut options: CompareOptions,
    on_event: Channel<ComparisonEvent>,
) -> Result<String, CommandError> {
    options.exclusions = fileverge_engine::normalize_rules(&options.exclusions);
    let (left, right) = (PathBuf::from(left), PathBuf::from(right));
    {
        let (left, right) = (left.clone(), right.clone());
        blocking(move || fileverge_engine::validate_selection(&left, &right)).await??;
    }

    let id = uuid::Uuid::new_v4().to_string();
    let cancel = CancelToken::new();
    comparisons.insert_running(&id, cancel.clone());

    let registry = comparisons.inner().clone();
    let store = store.inner().clone();
    let thread_id = id.clone();
    let spawned = std::thread::Builder::new().name("comparison".into()).spawn(move || {
        let last_sent = Mutex::new(Instant::now() - PROGRESS_INTERVAL);
        let on_progress = |progress: Progress| {
            let mut last = last_sent.lock().unwrap_or_else(|p| p.into_inner());
            if last.elapsed() >= PROGRESS_INTERVAL {
                *last = Instant::now();
                // A closed channel means the window went away; the comparison still finishes.
                let _ = on_event.send(ComparisonEvent::Progress { progress });
            }
        };
        match fileverge_engine::run_comparison(&left, &right, &options, &cancel, &on_progress) {
            Ok(report) => {
                let info = Box::new(ComparisonInfo::of(&thread_id, &report));
                let finished = registry.finish(&thread_id, report);
                let _ = on_event.send(ComparisonEvent::Finished { info });
                // Saved after the results are shown, so a large history write never delays them.
                if let Some(finished) = finished {
                    let keep = store.settings().ok().flatten().unwrap_or_default().normalized().history_limit;
                    if let Err(message) = store.save_comparison(&thread_id, &finished.report, keep) {
                        let _ = on_event.send(ComparisonEvent::NotSaved { message });
                    }
                }
            }
            Err(error) => {
                registry.discard(&thread_id);
                let _ = on_event.send(ComparisonEvent::Rejected { error });
            }
        }
    });
    if let Err(error) = spawned {
        comparisons.discard(&id);
        return Err(CommandError::Internal { message: error.to_string() });
    }
    Ok(id)
}

#[tauri::command]
pub fn cancel_comparison(comparisons: State<'_, Comparisons>, id: String) -> Result<(), CommandError> {
    if comparisons.cancel(&id) { Ok(()) } else { Err(CommandError::UnknownComparison) }
}

fn finished(comparisons: &Comparisons, id: &str) -> Result<Arc<Finished>, CommandError> {
    match comparisons.get(id) {
        Lookup::Unknown => Err(CommandError::UnknownComparison),
        Lookup::Running => Err(CommandError::StillRunning),
        Lookup::Finished(finished) => Ok(finished),
    }
}

/// Returns one page of a finished comparison's results, filtered, searched and sorted by `query`.
#[tauri::command]
pub async fn query_results(
    comparisons: State<'_, Comparisons>,
    id: String,
    query: ResultQuery,
    offset: u32,
    limit: u32,
) -> Result<ResultPage, CommandError> {
    let finished = finished(&comparisons, &id)?;
    blocking(move || {
        let view = finished.view(&query);
        let report = &finished.report;
        let path = |index: usize, side| report.entry_path(index, side).map(|p| p.display().to_string());
        let total = view.indices.len();
        let start = (offset as usize).min(total);
        let end = start.saturating_add(limit.clamp(1, MAX_PAGE_SIZE) as usize).min(total);
        let rows = view.indices[start..end]
            .iter()
            .map(|&index| {
                let i = index as usize;
                let record = &report.records[i];
                ResultRow {
                    index,
                    record: record.clone(),
                    reason_text: record.reason.describe(record.status),
                    note_texts: record.notes.iter().map(|n| n.describe()).collect(),
                    left_path: path(i, Side::Left),
                    right_path: path(i, Side::Right),
                    inspectable: fileverge_engine::is_inspectable(record),
                }
            })
            .collect();
        ResultPage { total: u32::try_from(total).unwrap_or(u32::MAX), counts: view.counts.clone(), rows }
    })
    .await
}

/// Opens the system file manager with the entry selected. Read-only: nothing is launched or changed.
#[tauri::command]
pub async fn reveal_entry(
    comparisons: State<'_, Comparisons>,
    id: String,
    index: u32,
    side: Side,
) -> Result<(), CommandError> {
    let finished = finished(&comparisons, &id)?;
    let path = finished.report.entry_path(index as usize, side).ok_or(CommandError::NoEntry)?;
    blocking(move || tauri_plugin_opener::reveal_item_in_dir(path))
        .await?
        .map_err(|e| CommandError::System { message: e.to_string() })
}

/// Reads the two files of a differing result again and explains how they differ. Starting an
/// inspection cancels the previous one, so only the result on screen is ever being read.
/// `ticket` is chosen by the caller and identifies this inspection to `cancel_inspection`.
#[tauri::command]
pub async fn inspect_entry(
    comparisons: State<'_, Comparisons>,
    inspection: State<'_, CurrentInspection>,
    id: String,
    index: u32,
    ticket: u32,
) -> Result<Inspection, CommandError> {
    let finished = finished(&comparisons, &id)?;
    let cancel = inspection.replace(ticket);
    blocking(move || fileverge_engine::inspect(&finished.report, index as usize, &cancel))
        .await?
        .map_err(|error| CommandError::Inspect { error })
}

#[tauri::command]
pub fn cancel_inspection(inspection: State<'_, CurrentInspection>, ticket: u32) {
    inspection.cancel(ticket);
}

#[tauri::command]
pub fn copy_text(app: AppHandle, text: String) -> Result<(), CommandError> {
    app.clipboard().write_text(text).map_err(|e| CommandError::System { message: e.to_string() })
}

/// Forgets a comparison's results in memory. History is not affected.
#[tauri::command]
pub fn discard_comparison(comparisons: State<'_, Comparisons>, id: String) {
    comparisons.discard(&id);
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LoadedSettings {
    pub settings: Settings,
    /// Why the saved settings could not be used. The defaults apply meanwhile.
    pub problem: Option<String>,
}

#[tauri::command]
pub async fn get_settings(store: State<'_, Store>) -> Result<LoadedSettings, CommandError> {
    let store = store.inner().clone();
    blocking(move || match store.settings() {
        Ok(saved) => LoadedSettings { settings: saved.unwrap_or_default().normalized(), problem: None },
        Err(problem) => LoadedSettings { settings: Settings::default(), problem: Some(problem) },
    })
    .await
}

/// Saves the settings and returns them as stored (rules tidied, numbers in range).
#[tauri::command]
pub async fn save_settings(store: State<'_, Store>, settings: Settings) -> Result<Settings, CommandError> {
    let store = store.inner().clone();
    let settings = settings.normalized();
    blocking(move || store.save_settings(&settings).map(|()| settings)).await?.map_err(storage)
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HistoryList {
    /// Newest first.
    pub entries: Vec<ComparisonInfo>,
    /// Space the history takes on disk.
    #[ts(type = "number")]
    pub bytes: u64,
}

#[tauri::command]
pub async fn list_history(store: State<'_, Store>) -> Result<HistoryList, CommandError> {
    let store = store.inner().clone();
    blocking(move || {
        let entries = store
            .history()?
            .iter()
            .map(|saved| ComparisonInfo::new(&saved.id, &saved.report, saved.record_count))
            .collect();
        Ok(HistoryList { entries, bytes: store.size().unwrap_or(0) })
    })
    .await?
    .map_err(storage)
}

/// Loads a saved comparison's results so they can be browsed and exported like a new one.
#[tauri::command]
pub async fn open_history(
    comparisons: State<'_, Comparisons>,
    store: State<'_, Store>,
    id: String,
) -> Result<ComparisonInfo, CommandError> {
    if let Lookup::Finished(finished) = comparisons.get(&id) {
        return Ok(ComparisonInfo::of(&id, &finished.report));
    }
    let store = store.inner().clone();
    let registry = comparisons.inner().clone();
    blocking(move || {
        let report = store.load(&id).map_err(storage)?.ok_or(CommandError::UnknownComparison)?;
        let finished = registry.insert_finished(&id, report);
        Ok(ComparisonInfo::of(&id, &finished.report))
    })
    .await?
}

#[tauri::command]
pub async fn delete_history(store: State<'_, Store>, id: String) -> Result<(), CommandError> {
    let store = store.inner().clone();
    blocking(move || store.delete(&id)).await?.map_err(storage)
}

#[tauri::command]
pub async fn clear_history(store: State<'_, Store>) -> Result<(), CommandError> {
    let store = store.inner().clone();
    blocking(move || store.clear()).await?.map_err(storage)
}

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ReportFormat {
    Csv,
    Html,
}

/// Writes a report of a finished comparison to `path`, which the user chose in a save dialog.
/// Refuses to write inside a compared folder: that would change the folder being verified.
#[tauri::command]
pub async fn export_report(
    app: AppHandle,
    comparisons: State<'_, Comparisons>,
    store: State<'_, Store>,
    id: String,
    format: ReportFormat,
    path: String,
) -> Result<(), CommandError> {
    let finished = finished(&comparisons, &id)?;
    let store = store.inner().clone();
    let generator = format!("Fileverge {}", app.package_info().version);
    blocking(move || {
        let path = PathBuf::from(path);
        if let Some(side) = compared_folder_containing(&finished.report, &path) {
            return Err(CommandError::ReportInsideComparedFolder { side });
        }
        let settings = store.settings().ok().flatten().unwrap_or_default();
        let context = ReportContext {
            time_zone: &chrono::Local,
            generated_at_ms: chrono::Utc::now().timestamp_millis(),
            include_identical: settings.report_identical_files,
            generator: &generator,
        };
        let contents = match format {
            ReportFormat::Csv => fileverge_engine::csv_report(&finished.report, &context),
            ReportFormat::Html => fileverge_engine::html_report(&finished.report, &context),
        };
        std::fs::write(&path, contents).map_err(|e| CommandError::System {
            message: format!("It could not be written — {}.", fileverge_engine::describe_io_error(&e)),
        })
    })
    .await?
}

/// The side whose compared folder would contain a file written at `target`.
fn compared_folder_containing(report: &ComparisonReport, target: &Path) -> Option<Side> {
    if report.comparison_type != ComparisonType::Folder {
        return None;
    }
    // The file may not exist yet, so its folder is resolved instead. Resolving follows links and
    // normalises spelling, so `C:\data\..\data` and a linked path both count.
    let folder = std::fs::canonicalize(target.parent()?).ok()?;
    [(Side::Left, &report.left_root), (Side::Right, &report.right_root)]
        .into_iter()
        .find(|(_, root)| std::fs::canonicalize(root).is_ok_and(|root| folder.starts_with(root)))
        .map(|(side, _)| side)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fileverge_engine::CompareOptions;

    fn report(left: &Path, right: &Path) -> ComparisonReport {
        ComparisonReport {
            comparison_type: ComparisonType::Folder,
            left_root: left.display().to_string(),
            right_root: right.display().to_string(),
            options: CompareOptions::default(),
            started_at_ms: 0,
            outcome: Outcome::Completed,
            summary: Summary::default(),
            duration_ms: 0,
            records: Vec::new(),
        }
    }

    #[test]
    fn reports_may_not_be_written_inside_a_compared_folder() {
        let (left, right, elsewhere) =
            (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::create_dir(right.path().join("sub")).unwrap();
        let report = report(left.path(), right.path());
        assert_eq!(compared_folder_containing(&report, &left.path().join("r.html")), Some(Side::Left));
        assert_eq!(compared_folder_containing(&report, &right.path().join("sub").join("r.csv")), Some(Side::Right));
        assert_eq!(compared_folder_containing(&report, &elsewhere.path().join("r.html")), None);
        // A sibling whose name merely starts the same is not inside.
        let sibling = PathBuf::from(format!("{}-reports", left.path().display()));
        std::fs::create_dir(&sibling).unwrap();
        assert_eq!(compared_folder_containing(&report, &sibling.join("r.html")), None);
        std::fs::remove_dir(&sibling).unwrap();
    }
}
