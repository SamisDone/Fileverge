//! Recursive, read-only enumeration of a folder into a flat manifest.

use std::fs::{self, DirEntry, FileType, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::cancel::CancelToken;
use crate::exclude::ExclusionRules;
use crate::matching::display_path;
use crate::model::{EntryKind, IoProblem, Progress, Side};

/// A failure recorded against one entry. The rest of the scan carries on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryProblem {
    pub problem: IoProblem,
    pub message: String,
}

impl EntryProblem {
    fn from_io(error: &io::Error) -> Self {
        Self { problem: IoProblem::classify(error), message: error.to_string() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedEntry {
    /// Path relative to the scanned root.
    pub relative: PathBuf,
    pub kind: EntryKind,
    /// Only meaningful for regular files.
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// For folders: their contents could not be (fully) listed. For other entries: metadata was unreadable.
    pub problem: Option<EntryProblem>,
    /// The exclusion rule this entry matched. An excluded folder's contents are not listed.
    pub excluded_by: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Manifest {
    /// The selected folder, or for file comparisons the selected file itself.
    pub root: PathBuf,
    pub entries: Vec<ScannedEntry>,
    /// Some entries directly inside the root could not be listed.
    pub root_problem: Option<EntryProblem>,
    /// File comparison: `root` is the file and the single entry is named after the left file,
    /// so two selected files pair up whatever their names.
    pub single_file: bool,
}

impl Manifest {
    pub fn path_of(&self, entry: &ScannedEntry) -> PathBuf {
        if self.single_file { self.root.clone() } else { self.root.join(&entry.relative) }
    }
}

#[derive(Debug)]
pub enum ScanError {
    Cancelled,
    /// The selected folder itself could not be listed, so nothing about it is known.
    RootUnreadable(io::Error),
}

/// Lists every entry below `root` without following symbolic links (PRD §16.1). Entries matching
/// `exclusions` are recorded as excluded and, if they are folders, not entered.
pub fn scan_folder(
    root: &Path,
    side: Side,
    exclusions: &ExclusionRules,
    cancel: &CancelToken,
    progress: &(dyn Fn(Progress) + Sync),
) -> Result<Manifest, ScanError> {
    let mut entries: Vec<ScannedEntry> = Vec::new();
    let mut root_problem: Option<EntryProblem> = None;
    // Folders still to list: relative path plus the index of the folder's own entry (None for the root).
    let mut pending: Vec<(PathBuf, Option<usize>)> = vec![(PathBuf::new(), None)];

    while let Some((dir_relative, dir_index)) = pending.pop() {
        if cancel.is_cancelled() {
            return Err(ScanError::Cancelled);
        }
        let listing = match fs::read_dir(root.join(&dir_relative)) {
            Ok(listing) => listing,
            Err(error) => match dir_index {
                None => return Err(ScanError::RootUnreadable(error)),
                Some(index) => {
                    entries[index].problem = Some(EntryProblem::from_io(&error));
                    continue;
                }
            },
        };

        for item in listing {
            if cancel.is_cancelled() {
                return Err(ScanError::Cancelled);
            }
            let dir_entry = match item {
                Ok(dir_entry) => dir_entry,
                Err(error) => {
                    // Keep going: other entries in this folder may still be listable.
                    let slot = match dir_index {
                        None => &mut root_problem,
                        Some(index) => &mut entries[index].problem,
                    };
                    slot.get_or_insert_with(|| EntryProblem::from_io(&error));
                    continue;
                }
            };
            let mut entry = describe_entry(&dir_entry, dir_relative.join(dir_entry.file_name()));
            if !exclusions.is_empty() {
                let is_folder = entry.kind == EntryKind::Directory;
                entry.excluded_by = exclusions.matching(&display_path(&entry.relative), is_folder).map(str::to_owned);
            }
            if entry.kind == EntryKind::Directory && entry.excluded_by.is_none() {
                pending.push((entry.relative.clone(), Some(entries.len())));
            }
            entries.push(entry);
            progress(Progress::Scanning { side, entries_found: saturating_u32(entries.len()) });
        }
    }

    Ok(Manifest { root: root.to_path_buf(), entries, root_problem, single_file: false })
}

/// Describes a single selected file for file-to-file comparison, recorded under `name`.
/// The user chose this path explicitly, so a symbolic link here is followed.
pub fn scan_single_file(path: &Path, name: &Path) -> Manifest {
    let name = name.to_path_buf();
    let entry = match fs::metadata(path) {
        Ok(metadata) => ScannedEntry {
            relative: name,
            kind: kind_of(metadata.file_type()),
            size: metadata.len(),
            modified: metadata.modified().ok(),
            problem: None,
            excluded_by: None,
        },
        Err(error) => ScannedEntry {
            relative: name,
            kind: EntryKind::Unknown,
            size: 0,
            modified: None,
            problem: Some(EntryProblem::from_io(&error)),
            excluded_by: None,
        },
    };
    Manifest { root: path.to_path_buf(), entries: vec![entry], root_problem: None, single_file: true }
}

fn describe_entry(dir_entry: &DirEntry, relative: PathBuf) -> ScannedEntry {
    let unknown = |error: &io::Error| ScannedEntry {
        relative: relative.clone(),
        kind: EntryKind::Unknown,
        size: 0,
        modified: None,
        problem: Some(EntryProblem::from_io(error)),
        excluded_by: None,
    };
    // Neither call follows symbolic links.
    let kind = match dir_entry.file_type() {
        Ok(file_type) => kind_of(file_type),
        Err(error) => return unknown(&error),
    };
    if kind != EntryKind::File {
        return ScannedEntry { relative, kind, size: 0, modified: None, problem: None, excluded_by: None };
    }
    match dir_entry.metadata() {
        Ok(metadata) => file_entry(relative, &metadata),
        Err(error) => unknown(&error),
    }
}

fn file_entry(relative: PathBuf, metadata: &Metadata) -> ScannedEntry {
    ScannedEntry {
        relative,
        kind: EntryKind::File,
        size: metadata.len(),
        modified: metadata.modified().ok(),
        problem: None,
        excluded_by: None,
    }
}

fn kind_of(file_type: FileType) -> EntryKind {
    // `is_symlink` is checked first: on Windows it also covers junctions, which `is_dir` excludes.
    if file_type.is_symlink() {
        EntryKind::Symlink
    } else if file_type.is_dir() {
        EntryKind::Directory
    } else if file_type.is_file() {
        EntryKind::File
    } else {
        EntryKind::Other
    }
}

pub(crate) fn saturating_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
