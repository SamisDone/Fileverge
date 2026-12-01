//! Types shared by every stage of a comparison and exported to the frontend.
//!
//! Status and reason definitions live here and nowhere else (PRD §14.1).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One of the two locations being compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Side {
    Left,
    Right,
}

/// What a filesystem entry is. Symbolic links are never followed (PRD §16.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum EntryKind {
    File,
    Directory,
    /// Symbolic link, or on Windows a junction / other name-surrogate reparse point.
    Symlink,
    /// Sockets, FIFOs, devices and anything else that is not a regular file or folder.
    Other,
    /// The entry was listed but its metadata could not be read.
    Unknown,
}

/// The outcome for one relative path (PRD FR-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ComparisonStatus {
    /// Present on both sides and SHA-256 content verification succeeded.
    Identical,
    /// Present on both sides and the contents (or entry kinds) differ.
    Different,
    OnlyLeft,
    OnlyRight,
    /// Could not be reliably verified. Never to be treated as identical.
    UnableToCompare,
    /// Deliberately not compared (symbolic links, special files).
    Skipped,
    /// Matched an exclusion rule, so not compared. A folder's contents are not listed at all.
    Excluded,
}

/// Why an I/O operation failed, reduced to the cases a person can act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum IoProblem {
    PermissionDenied,
    /// The entry disappeared between being listed and being read.
    NotFound,
    /// Another program holds the file open exclusively (Windows sharing violation).
    InUse,
    Other,
}

/// Explains a record's status. The frontend turns these into sentences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum Reason {
    /// Identical: both files were read completely and their SHA-256 hashes match.
    ContentVerified,
    /// Different: sizes differ, so no hashing was needed.
    SizeDiffers,
    /// Different: same size, different SHA-256.
    ContentDiffers,
    /// Different: e.g. a file on one side and a folder on the other.
    KindDiffers,
    /// Only on one side.
    Missing,
    /// Unable to compare: an I/O operation failed on the given side.
    Io { side: Side, problem: IoProblem, message: String },
    /// Unable to compare: a folder's contents could not be listed, so files inside it are unknown.
    FolderUnreadable { side: Side, problem: IoProblem, message: String },
    /// Unable to compare: the file's size or modification time changed while it was being compared.
    ChangedDuringComparison { side: Side },
    /// Unable to compare: under case-insensitive matching, several entries on one side share this name.
    CaseCollision { side: Side },
    /// Unable to compare: the comparison was cancelled before this file was checked.
    Cancelled,
    /// Skipped: symbolic links are not followed.
    Symlink,
    /// Skipped: special filesystem entry (socket, FIFO, device, ...).
    SpecialEntry,
    /// Excluded: matched this exclusion rule (as the user wrote it).
    Excluded { rule: String },
}

/// Extra observations that do not change the status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum Note {
    /// Modification times differ by more than the timestamp tolerance.
    ModifiedTimeDiffers,
    /// Matched case-insensitively; the right side spells the name differently.
    NameCaseDiffers { right_name: String },
    /// Matched case-sensitively, but the other side has an entry whose name differs only in case.
    CaseOnlyCounterpart { other_path: String },
}

/// What was observed about one side of a record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EntryInfo {
    pub kind: EntryKind,
    /// Size in bytes. Only set for regular files.
    #[ts(type = "number | null")]
    pub size: Option<u64>,
    /// Modification time in milliseconds since the Unix epoch.
    #[ts(type = "number | null")]
    pub modified_ms: Option<i64>,
    /// Lowercase hex SHA-256. Only set when hashing completed.
    pub sha256: Option<String>,
}

/// The comparison result for one relative path (PRD §13 ComparisonResult).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResultRecord {
    /// Relative path with `/` separators, as spelled on the left (or right, if only there).
    pub relative_path: String,
    pub status: ComparisonStatus,
    pub reason: Reason,
    pub notes: Vec<Note>,
    pub left: Option<EntryInfo>,
    pub right: Option<EntryInfo>,
}

impl ResultRecord {
    /// True when this record describes folders rather than files.
    /// A file on one side and a folder on the other counts as a file-level difference.
    pub fn is_directory(&self) -> bool {
        let is_dir = |e: &Option<EntryInfo>| e.as_ref().is_none_or(|e| e.kind == EntryKind::Directory);
        is_dir(&self.left) && is_dir(&self.right)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ComparisonType {
    File,
    Folder,
}

/// How relative paths from the two sides are paired up (PRD §16.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CasePolicy {
    Sensitive,
    Insensitive,
}

impl CasePolicy {
    /// Windows filesystems are case-insensitive by default; Linux filesystems are not.
    pub fn platform_default() -> Self {
        if cfg!(windows) { Self::Insensitive } else { Self::Sensitive }
    }
}

/// What the comparison is for (PRD §7). The engine verifies content the same way for every
/// preset; presets choose the default exclusions and how the outcome is worded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Preset {
    General,
    /// The left side is the original and the right side is the backup.
    Backup,
    Developer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CompareOptions {
    pub preset: Preset,
    pub case_policy: CasePolicy,
    /// Maximum number of file pairs hashed at the same time. Clamped to 1..=16.
    pub concurrency: u32,
    /// Exclusion rules (see [`crate::ExclusionRules`]). Folder comparisons only.
    pub exclusions: Vec<String>,
}

impl Default for CompareOptions {
    fn default() -> Self {
        Self {
            preset: Preset::General,
            case_policy: CasePolicy::platform_default(),
            concurrency: 4,
            exclusions: Vec::new(),
        }
    }
}

/// Whether a run finished. Anything but `Completed` means the results are partial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum Outcome {
    Completed,
    Cancelled,
    Failed { message: String },
}

/// Counts derived from the result records (PRD FR-05). Never maintained separately.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Summary {
    /// File-level records (everything that is not a folder-only record).
    pub files_examined: u32,
    pub identical: u32,
    pub different: u32,
    pub only_left: u32,
    pub only_right: u32,
    pub unable_to_compare: u32,
    pub skipped: u32,
    /// Files and folders matched by an exclusion rule. Neither is counted in `files_examined`.
    pub excluded_files: u32,
    pub excluded_folders: u32,
    /// Identical files whose modification times differ.
    pub identical_with_metadata_differences: u32,
    pub folders_only_left: u32,
    pub folders_only_right: u32,
    /// Folders whose contents could not be listed; files inside them are not counted anywhere.
    pub folders_unreadable: u32,
    /// Bytes read while hashing.
    #[ts(type = "number")]
    pub bytes_hashed: u64,
}

/// Everything a finished (or stopped) comparison produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ComparisonReport {
    pub comparison_type: ComparisonType,
    pub left_root: String,
    pub right_root: String,
    pub options: CompareOptions,
    /// When the comparison started, in milliseconds since the Unix epoch.
    #[ts(type = "number")]
    pub started_at_ms: i64,
    pub outcome: Outcome,
    pub summary: Summary,
    #[ts(type = "number")]
    pub duration_ms: u64,
    /// Sorted by relative path.
    pub records: Vec<ResultRecord>,
}

/// Progress updates. Emitted often; consumers should throttle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "stage", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum Progress {
    Scanning {
        side: Side,
        entries_found: u32,
    },
    Comparing {
        files_done: u32,
        files_total: u32,
        #[ts(type = "number")]
        bytes_done: u64,
        #[ts(type = "number")]
        bytes_total: u64,
        current_path: Option<String>,
    },
}
