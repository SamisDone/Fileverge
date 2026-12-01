//! Fileverge comparison engine.
//!
//! Read-only by construction: files are only ever opened for reading and nothing is written
//! to either location. Pipeline: validate → scan both sides (not entering excluded folders) →
//! pair by relative path → classify → verify same-size files by SHA-256 → derive the summary.
//! Reports (CSV, HTML) and every sentence describing a result are produced here too.

mod cancel;
mod compare;
mod describe;
mod exclude;
mod hash;
mod inspect;
mod io_problem;
mod matching;
mod model;
mod query;
mod report;
mod scan;
mod summary;
mod validate;

use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

pub use cancel::CancelToken;
pub use compare::{CompareOutput, MAX_CONCURRENCY, MODIFIED_TIME_TOLERANCE, compare_manifests};
pub use describe::{Verdict, VerdictTone, describe_io_error};
pub use exclude::{DEVELOPER_EXCLUSIONS, ExclusionRules, normalize_rules};
pub use hash::{Expected, HASH_BUFFER_BYTES, HashError, hash_file};
pub use inspect::{
    BlockKind, ByteDifference, ContentKind, DiffBlock, InspectError, Inspection, LineEndings, LinePair, MAX_TEXT_BYTES,
    Span, TextDifference, TextEncoding, TextSide, inspect, is_inspectable,
};
pub use matching::{ROOT_DISPLAY_PATH, display_path};
pub use model::*;
pub use query::{ResultQuery, ResultView, SortDirection, SortKey, StatusCounts};
pub use report::{ReportContext, csv_report, html_report};
pub use scan::{EntryProblem, Manifest, ScanError, ScannedEntry, scan_folder, scan_single_file};
pub use validate::{SelectionError, inspect_location, validate_selection};

/// Runs a full comparison. Only selection problems are returned as errors; anything that goes
/// wrong after validation is reflected in the report's [`Outcome`] and records.
pub fn run_comparison(
    left: &Path,
    right: &Path,
    options: &CompareOptions,
    cancel: &CancelToken,
    progress: &(dyn Fn(Progress) + Sync),
) -> Result<ComparisonReport, SelectionError> {
    let comparison_type = validate_selection(left, right)?;
    let started = Instant::now();
    let started_at_ms = compare::unix_millis(SystemTime::now()).unwrap_or(0);
    let finish = |outcome: Outcome, records: Vec<ResultRecord>, bytes_hashed: u64| ComparisonReport {
        comparison_type,
        left_root: left.display().to_string(),
        right_root: right.display().to_string(),
        options: options.clone(),
        started_at_ms,
        outcome,
        summary: Summary::from_records(&records, bytes_hashed),
        duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        records,
    };

    let manifests = match comparison_type {
        ComparisonType::File => {
            let name = left.file_name().map_or_else(|| left.to_path_buf(), PathBuf::from);
            Ok((scan_single_file(left, &name), scan_single_file(right, &name)))
        }
        ComparisonType::Folder => {
            let rules = ExclusionRules::new(&options.exclusions, options.case_policy);
            let scan =
                |root: &Path, side: Side| scan_folder(root, side, &rules, cancel, progress).map_err(|e| (side, e));
            scan(left, Side::Left).and_then(|l| scan(right, Side::Right).map(|r| (l, r)))
        }
    };
    let (left_manifest, right_manifest) = match manifests {
        Ok(manifests) => manifests,
        Err((_, ScanError::Cancelled)) => return Ok(finish(Outcome::Cancelled, Vec::new(), 0)),
        Err((side, ScanError::RootUnreadable(error))) => {
            let which = if side == Side::Left { "left" } else { "right" };
            let message = format!("The {which} folder could not be read — {}.", describe::describe_io_error(&error));
            return Ok(finish(Outcome::Failed { message }, Vec::new(), 0));
        }
    };

    let output =
        compare_manifests(&left_manifest, &right_manifest, options.case_policy, options.concurrency, cancel, progress);
    // Decided by the records, not the flag: a cancel that arrives after the last file was
    // verified leaves nothing unverified, so the run really is complete.
    let outcome = if output.records.iter().any(|r| r.reason == Reason::Cancelled) {
        Outcome::Cancelled
    } else {
        Outcome::Completed
    };
    Ok(finish(outcome, output.records, output.bytes_hashed))
}
