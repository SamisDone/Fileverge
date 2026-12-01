//! Classifies matched pairs and verifies same-size files by SHA-256 (PRD FR-03, FR-04).

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::cancel::CancelToken;
use crate::hash::{self, Expected, HashError};
use crate::matching::{self, Pair, ROOT_DISPLAY_PATH};
use crate::model::{
    CasePolicy, ComparisonStatus, EntryInfo, EntryKind, IoProblem, Note, Progress, Reason, ResultRecord, Side,
};
use crate::scan::{EntryProblem, Manifest, ScannedEntry, saturating_u32};

/// Modification times closer than this are treated as equal. FAT32 stores times with
/// two-second precision, so copies to such drives routinely differ by up to that much.
pub const MODIFIED_TIME_TOLERANCE: Duration = Duration::from_secs(2);

pub const MAX_CONCURRENCY: u32 = 16;

pub struct CompareOutput {
    /// Sorted by match key.
    pub records: Vec<ResultRecord>,
    pub bytes_hashed: u64,
}

/// A same-size file pair waiting for content verification.
struct HashTask {
    record_index: usize,
    relative_path: String,
    left_path: PathBuf,
    right_path: PathBuf,
    left: Expected,
    right: Expected,
}

struct TaskResult {
    record_index: usize,
    left_hash: Option<String>,
    right_hash: Option<String>,
    /// Set when verification could not finish. `None` means both hashes are present.
    failure: Option<Reason>,
}

pub fn compare_manifests(
    left: &Manifest,
    right: &Manifest,
    case_policy: CasePolicy,
    concurrency: u32,
    cancel: &CancelToken,
    progress: &(dyn Fn(Progress) + Sync),
) -> CompareOutput {
    let mut records = Vec::new();
    for (side, manifest) in [(Side::Left, left), (Side::Right, right)] {
        if let Some(problem) = &manifest.root_problem {
            records.push(root_unreadable_record(side, problem));
        }
    }

    let pairs = matching::pair_entries(left, right, case_policy);
    let mut tasks = Vec::new();
    for pair in &pairs {
        let Some(record) = classify(pair) else { continue };
        if needs_hash(&record) {
            let (l, r) = (pair.left.expect("both sides present"), pair.right.expect("both sides present"));
            tasks.push(HashTask {
                record_index: records.len(),
                relative_path: pair.relative_path.clone(),
                left_path: left.path_of(l),
                right_path: right.path_of(r),
                left: Expected { size: l.size, modified: l.modified },
                right: Expected { size: r.size, modified: r.modified },
            });
        }
        records.push(record);
    }

    let (results, bytes_hashed) = run_hash_tasks(&tasks, concurrency, cancel, progress);
    for result in results {
        apply_hash_result(&mut records[result.record_index], result);
    }
    CompareOutput { records, bytes_hashed }
}

/// Decides everything that can be decided without reading file contents.
/// Returns `None` for folders present on both sides: their files are reported individually.
fn classify(pair: &Pair<'_>) -> Option<ResultRecord> {
    let record = |status, reason| ResultRecord {
        relative_path: pair.relative_path.clone(),
        status,
        reason,
        notes: pair.notes.clone(),
        left: pair.left.map(entry_info),
        right: pair.right.map(entry_info),
    };
    use ComparisonStatus as S;

    // Exclusion comes first: the user chose not to compare this entry, whatever state it is in.
    let excluded_by = |entry: Option<&ScannedEntry>| entry.and_then(|e| e.excluded_by.clone());
    if let Some(rule) = excluded_by(pair.left).or_else(|| excluded_by(pair.right)) {
        return Some(record(S::Excluded, Reason::Excluded { rule }));
    }
    if let Some(side) = pair.collision {
        return Some(record(S::UnableToCompare, Reason::CaseCollision { side }));
    }
    if let Some((side, problem)) = &pair.other_side_unlisted {
        return Some(record(S::UnableToCompare, folder_unreadable(*side, problem)));
    }

    let (left, right) = match (pair.left, pair.right) {
        (Some(left), Some(right)) => (left, right),
        (Some(entry), None) | (None, Some(entry)) => {
            let side = if pair.left.is_some() { Side::Left } else { Side::Right };
            let missing_status = if side == Side::Left { S::OnlyLeft } else { S::OnlyRight };
            let (status, reason) = match (entry.kind, &entry.problem) {
                (_, Some(problem)) => (S::UnableToCompare, problem_reason(side, entry.kind, problem)),
                (EntryKind::Symlink, None) => (S::Skipped, Reason::Symlink),
                (EntryKind::Other, None) => (S::Skipped, Reason::SpecialEntry),
                _ => (missing_status, Reason::Missing),
            };
            return Some(record(status, reason));
        }
        (None, None) => unreachable!("pairs always have at least one side"),
    };

    for (side, entry) in [(Side::Left, left), (Side::Right, right)] {
        if entry.kind == EntryKind::Unknown {
            let problem = entry.problem.as_ref().expect("unknown entries always carry a problem");
            return Some(record(S::UnableToCompare, problem_reason(side, entry.kind, problem)));
        }
    }
    if left.kind != right.kind {
        return Some(record(S::Different, Reason::KindDiffers));
    }
    for (side, entry) in [(Side::Left, left), (Side::Right, right)] {
        if let Some(problem) = &entry.problem {
            return Some(record(S::UnableToCompare, problem_reason(side, entry.kind, problem)));
        }
    }

    match left.kind {
        EntryKind::Directory => None,
        EntryKind::Symlink => Some(record(S::Skipped, Reason::Symlink)),
        EntryKind::Other => Some(record(S::Skipped, Reason::SpecialEntry)),
        EntryKind::Unknown => unreachable!("handled above"),
        EntryKind::File => {
            let mut result = if left.size != right.size {
                record(S::Different, Reason::SizeDiffers)
            } else {
                // Placeholder until hashing finishes. If the run is cancelled first, this is the
                // honest final state, so nothing unverified can ever surface as identical.
                record(S::UnableToCompare, Reason::Cancelled)
            };
            if modified_times_differ(left.modified, right.modified) {
                result.notes.push(Note::ModifiedTimeDiffers);
            }
            Some(result)
        }
    }
}

fn needs_hash(record: &ResultRecord) -> bool {
    record.reason == Reason::Cancelled
}

fn run_hash_tasks(
    tasks: &[HashTask],
    concurrency: u32,
    cancel: &CancelToken,
    progress: &(dyn Fn(Progress) + Sync),
) -> (Vec<TaskResult>, u64) {
    let files_total = saturating_u32(tasks.len());
    let bytes_total: u64 = tasks.iter().map(|t| t.left.size + t.right.size).sum();
    let next_task = AtomicU32::new(0);
    let files_done = AtomicU32::new(0);
    let bytes_done = AtomicU64::new(0);
    let results = Mutex::new(Vec::with_capacity(tasks.len()));

    let report = |current_path: Option<&str>| {
        progress(Progress::Comparing {
            files_done: files_done.load(Ordering::Relaxed),
            files_total,
            bytes_done: bytes_done.load(Ordering::Relaxed),
            bytes_total,
            current_path: current_path.map(str::to_owned),
        });
    };

    let workers = concurrency.clamp(1, MAX_CONCURRENCY).min(files_total.max(1));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                let mut buffer = vec![0u8; hash::HASH_BUFFER_BYTES];
                loop {
                    if cancel.is_cancelled() {
                        break;
                    }
                    let index = next_task.fetch_add(1, Ordering::Relaxed) as usize;
                    let Some(task) = tasks.get(index) else { break };
                    report(Some(&task.relative_path));
                    let mut on_bytes = |n: u64| {
                        bytes_done.fetch_add(n, Ordering::Relaxed);
                        report(Some(&task.relative_path));
                    };
                    let result = verify_pair(task, &mut buffer, cancel, &mut on_bytes);
                    results.lock().expect("no worker panics while holding the lock").push(result);
                    files_done.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    report(None);

    let results = results.into_inner().expect("workers have finished");
    (results, bytes_done.into_inner())
}

fn verify_pair(task: &HashTask, buffer: &mut [u8], cancel: &CancelToken, on_bytes: &mut dyn FnMut(u64)) -> TaskResult {
    let mut result = TaskResult { record_index: task.record_index, left_hash: None, right_hash: None, failure: None };
    let sides = [(Side::Left, &task.left_path, task.left), (Side::Right, &task.right_path, task.right)];
    for (side, path, expected) in sides {
        match hash::hash_file(path, expected, buffer, cancel, on_bytes) {
            Ok(hash) => match side {
                Side::Left => result.left_hash = Some(hash),
                Side::Right => result.right_hash = Some(hash),
            },
            Err(error) => {
                result.failure = Some(match error {
                    HashError::Cancelled => Reason::Cancelled,
                    HashError::Changed => Reason::ChangedDuringComparison { side },
                    HashError::Io(error) => {
                        Reason::Io { side, problem: IoProblem::classify(&error), message: error.to_string() }
                    }
                });
                break;
            }
        }
    }
    result
}

fn apply_hash_result(record: &mut ResultRecord, result: TaskResult) {
    let set_hash = |info: &mut Option<EntryInfo>, hash: Option<String>| {
        if let Some(info) = info {
            info.sha256 = hash;
        }
    };
    let matching = result.failure.is_none() && result.left_hash == result.right_hash;
    set_hash(&mut record.left, result.left_hash);
    set_hash(&mut record.right, result.right_hash);
    (record.status, record.reason) = match result.failure {
        Some(reason) => (ComparisonStatus::UnableToCompare, reason),
        None if matching => (ComparisonStatus::Identical, Reason::ContentVerified),
        None => (ComparisonStatus::Different, Reason::ContentDiffers),
    };
}

fn problem_reason(side: Side, kind: EntryKind, problem: &EntryProblem) -> Reason {
    if kind == EntryKind::Directory {
        folder_unreadable(side, problem)
    } else {
        Reason::Io { side, problem: problem.problem, message: problem.message.clone() }
    }
}

fn folder_unreadable(side: Side, problem: &EntryProblem) -> Reason {
    Reason::FolderUnreadable { side, problem: problem.problem, message: problem.message.clone() }
}

fn root_unreadable_record(side: Side, problem: &EntryProblem) -> ResultRecord {
    let folder = Some(EntryInfo { kind: EntryKind::Directory, size: None, modified_ms: None, sha256: None });
    let (left, right) = match side {
        Side::Left => (folder, None),
        Side::Right => (None, folder),
    };
    ResultRecord {
        relative_path: ROOT_DISPLAY_PATH.to_owned(),
        status: ComparisonStatus::UnableToCompare,
        reason: folder_unreadable(side, problem),
        notes: Vec::new(),
        left,
        right,
    }
}

fn entry_info(entry: &ScannedEntry) -> EntryInfo {
    let is_file = entry.kind == EntryKind::File;
    EntryInfo {
        kind: entry.kind,
        size: is_file.then_some(entry.size),
        modified_ms: entry.modified.and_then(unix_millis),
        sha256: None,
    }
}

pub(crate) fn unix_millis(time: SystemTime) -> Option<i64> {
    match time.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_millis()).ok(),
        Err(before) => i64::try_from(before.duration().as_millis()).ok().map(|ms| -ms),
    }
}

fn modified_times_differ(left: Option<SystemTime>, right: Option<SystemTime>) -> bool {
    match (left, right) {
        (Some(l), Some(r)) => {
            let gap = l.duration_since(r).or_else(|_| r.duration_since(l)).unwrap_or_default();
            gap > MODIFIED_TIME_TOLERANCE
        }
        // An unknown time is not evidence of a difference.
        _ => false,
    }
}
