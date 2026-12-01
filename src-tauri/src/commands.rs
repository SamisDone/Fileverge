//! Tauri command handlers. They validate input, hand work to the engine and shape responses;
//! no comparison logic lives here.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use std::sync::Arc;

use fileverge_engine::{
    CancelToken, CompareOptions, ComparisonType, InspectError, Inspection, Outcome, Progress, ResultQuery,
    ResultRecord, SelectionError, Side, StatusCounts, Summary,
};
use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use ts_rs::TS;

use crate::comparisons::{Comparisons, CurrentInspection, Finished, Lookup};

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
    /// The operating system refused an action (opening a folder, using the clipboard).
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

#[derive(Clone, Serialize, TS)]
#[serde(tag = "event", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ComparisonEvent {
    Progress {
        progress: Progress,
    },
    Finished {
        comparison_type: ComparisonType,
        outcome: Outcome,
        summary: Summary,
        #[ts(type = "number")]
        duration_ms: u64,
        record_count: u32,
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

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, CommandError> {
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

/// Validates the selection, then runs the comparison on its own thread. Returns the comparison id.
/// Without `options`, the engine defaults apply (platform case policy, four hashing workers).
#[tauri::command]
pub async fn start_comparison(
    comparisons: State<'_, Comparisons>,
    left: String,
    right: String,
    options: Option<CompareOptions>,
    on_event: Channel<ComparisonEvent>,
) -> Result<String, CommandError> {
    let options = options.unwrap_or_default();
    let (left, right) = (PathBuf::from(left), PathBuf::from(right));
    {
        let (left, right) = (left.clone(), right.clone());
        blocking(move || fileverge_engine::validate_selection(&left, &right)).await??;
    }

    let id = uuid::Uuid::new_v4().to_string();
    let cancel = CancelToken::new();
    comparisons.insert_running(&id, cancel.clone());

    let registry = comparisons.inner().clone();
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
                let finished = ComparisonEvent::Finished {
                    comparison_type: report.comparison_type,
                    outcome: report.outcome.clone(),
                    summary: report.summary.clone(),
                    duration_ms: report.duration_ms,
                    record_count: u32::try_from(report.records.len()).unwrap_or(u32::MAX),
                };
                registry.finish(&thread_id, report);
                let _ = on_event.send(finished);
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

#[tauri::command]
pub fn discard_comparison(comparisons: State<'_, Comparisons>, id: String) {
    comparisons.discard(&id);
}
