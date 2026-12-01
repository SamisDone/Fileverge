//! Pairs entries from the two manifests by relative path (PRD §16.3).
//!
//! All path normalisation lives here: display paths always use `/`, and match keys
//! apply the case policy. Names are never lowercased for display.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use crate::model::{CasePolicy, ComparisonReport, ComparisonType, EntryKind, Note, Side};
use crate::scan::{EntryProblem, Manifest, ScannedEntry};

/// Key used for the selected folder itself (e.g. when its listing was incomplete).
pub(crate) const ROOT_KEY: &str = "";
pub const ROOT_DISPLAY_PATH: &str = ".";

#[derive(Debug)]
pub struct Pair<'a> {
    pub key: String,
    pub relative_path: String,
    pub left: Option<&'a ScannedEntry>,
    pub right: Option<&'a ScannedEntry>,
    /// Set when several entries on that side map to this key, so the pairing is ambiguous.
    pub collision: Option<Side>,
    /// Set for one-sided entries that sit inside a folder the other side could not list:
    /// their absence over there is unknown rather than proven.
    pub other_side_unlisted: Option<(Side, EntryProblem)>,
    pub notes: Vec<Note>,
}

/// `/`-separated relative path for display and reports. Non-UTF-8 bytes are replaced.
pub fn display_path(relative: &Path) -> String {
    relative.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

impl ComparisonReport {
    /// Full path of a record's entry on one side, or `None` if that side has no entry. Rebuilt
    /// from the selected location and the `/`-separated display path (the inverse of [`display_path`]),
    /// using the right side's own spelling when it differs only in case. Names that were not valid
    /// Unicode were replaced for display, so their rebuilt paths will not exist.
    pub fn entry_path(&self, index: usize, side: Side) -> Option<PathBuf> {
        let record = self.records.get(index)?;
        let (root, entry) = match side {
            Side::Left => (&self.left_root, &record.left),
            Side::Right => (&self.right_root, &record.right),
        };
        entry.as_ref()?;
        let root = PathBuf::from(root);
        if self.comparison_type == ComparisonType::File {
            return Some(root);
        }
        let right_spelling = record.notes.iter().find_map(|note| match note {
            Note::NameCaseDiffers { right_name } => Some(right_name.as_str()),
            _ => None,
        });
        let relative = match (side, right_spelling) {
            (Side::Right, Some(spelling)) => spelling,
            _ => record.relative_path.as_str(),
        };
        if relative == ROOT_DISPLAY_PATH {
            return Some(root);
        }
        Some(relative.split('/').fold(root, |path, part| path.join(part)))
    }
}

pub fn match_key(display: &str, policy: CasePolicy) -> String {
    match policy {
        CasePolicy::Sensitive => display.to_owned(),
        // Approximates the case folding Windows filesystems apply; exact for ASCII and common scripts.
        CasePolicy::Insensitive => display.to_lowercase(),
    }
}

/// Pairs every entry of `left` with the entry of `right` at the same relative path.
/// The result is sorted by match key.
pub fn pair_entries<'a>(left: &'a Manifest, right: &'a Manifest, policy: CasePolicy) -> Vec<Pair<'a>> {
    #[derive(Default)]
    struct Slot<'a> {
        left: Vec<(String, &'a ScannedEntry)>,
        right: Vec<(String, &'a ScannedEntry)>,
    }

    let mut slots: BTreeMap<String, Slot<'a>> = BTreeMap::new();
    for (side, manifest) in [(Side::Left, left), (Side::Right, right)] {
        for entry in &manifest.entries {
            let display = display_path(&entry.relative);
            let slot = slots.entry(match_key(&display, policy)).or_default();
            match side {
                Side::Left => slot.left.push((display, entry)),
                Side::Right => slot.right.push((display, entry)),
            }
        }
    }

    let mut pairs = Vec::with_capacity(slots.len());
    for (key, slot) in slots {
        let collision = if slot.left.len() > 1 {
            Some(Side::Left)
        } else if slot.right.len() > 1 {
            Some(Side::Right)
        } else {
            None
        };
        if collision.is_some() {
            // Report every entry involved separately; none of them can be paired reliably.
            let lefts = slot.left.into_iter().map(|(d, e)| (d, Some(e), None));
            let rights = slot.right.into_iter().map(|(d, e)| (d, None, Some(e)));
            for (display, l, r) in lefts.chain(rights) {
                pairs.push(Pair::new(key.clone(), display, l, r, collision));
            }
            continue;
        }

        let left_entry = slot.left.into_iter().next();
        let right_entry = slot.right.into_iter().next();
        let mut notes = Vec::new();
        if let (Some((left_display, _)), Some((right_display, _))) = (&left_entry, &right_entry)
            && left_display != right_display
        {
            notes.push(Note::NameCaseDiffers { right_name: right_display.clone() });
        }
        let display = match (&left_entry, &right_entry) {
            (Some((d, _)), _) | (None, Some((d, _))) => d.clone(),
            (None, None) => unreachable!("a slot is only created when an entry is inserted"),
        };
        let mut pair = Pair::new(key, display, left_entry.map(|(_, e)| e), right_entry.map(|(_, e)| e), None);
        pair.notes = notes;
        pairs.push(pair);
    }

    if policy == CasePolicy::Sensitive {
        note_case_only_counterparts(&mut pairs);
    }
    mark_entries_under_unlisted_folders(&mut pairs, left, right, policy);
    pairs
}

impl<'a> Pair<'a> {
    fn new(
        key: String,
        relative_path: String,
        left: Option<&'a ScannedEntry>,
        right: Option<&'a ScannedEntry>,
        collision: Option<Side>,
    ) -> Self {
        Self { key, relative_path, left, right, collision, other_side_unlisted: None, notes: Vec::new() }
    }

    fn only_side(&self) -> Option<Side> {
        match (self.left, self.right) {
            (Some(_), None) => Some(Side::Left),
            (None, Some(_)) => Some(Side::Right),
            _ => None,
        }
    }
}

/// Under case-sensitive matching, `Report.pdf` on the left and `report.pdf` on the right are
/// different paths. Flag them so people can see the likely explanation.
fn note_case_only_counterparts(pairs: &mut [Pair<'_>]) {
    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, pair) in pairs.iter().enumerate() {
        if pair.collision.is_none() && pair.only_side().is_some() {
            groups.entry(pair.relative_path.to_lowercase()).or_default().push(index);
        }
    }
    for indexes in groups.values() {
        for &index in indexes {
            let side = pairs[index].only_side();
            let counterparts: Vec<String> = indexes
                .iter()
                .filter(|&&other| pairs[other].only_side() != side)
                .map(|&other| pairs[other].relative_path.clone())
                .collect();
            for other_path in counterparts {
                pairs[index].notes.push(Note::CaseOnlyCounterpart { other_path });
            }
        }
    }
}

fn mark_entries_under_unlisted_folders(pairs: &mut [Pair<'_>], left: &Manifest, right: &Manifest, policy: CasePolicy) {
    let unlisted = |manifest: &Manifest| -> HashMap<String, EntryProblem> {
        let mut folders: HashMap<String, EntryProblem> = manifest
            .entries
            .iter()
            .filter(|e| e.kind == EntryKind::Directory)
            .filter_map(|e| e.problem.as_ref().map(|p| (match_key(&display_path(&e.relative), policy), p.clone())))
            .collect();
        if let Some(problem) = &manifest.root_problem {
            folders.insert(ROOT_KEY.to_owned(), problem.clone());
        }
        folders
    };
    let unlisted_left = unlisted(left);
    let unlisted_right = unlisted(right);
    if unlisted_left.is_empty() && unlisted_right.is_empty() {
        return;
    }

    for pair in pairs.iter_mut() {
        let (other_side, other_unlisted) = match pair.only_side() {
            Some(Side::Left) => (Side::Right, &unlisted_right),
            Some(Side::Right) => (Side::Left, &unlisted_left),
            None => continue,
        };
        let found = ancestor_keys(&pair.key).find_map(|ancestor| other_unlisted.get(ancestor));
        if let Some(problem) = found {
            pair.other_side_unlisted = Some((other_side, problem.clone()));
        }
    }
}

/// `a/b/c` yields `a/b`, `a`, and the root key.
fn ancestor_keys(key: &str) -> impl Iterator<Item = &str> {
    let parents = key.match_indices('/').map(|(i, _)| &key[..i]);
    std::iter::once(ROOT_KEY).chain(parents)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CompareOptions, ComparisonStatus, EntryInfo, Outcome, Reason, ResultRecord, Summary};
    use std::collections::HashSet;

    fn unique_keys(pairs: &[Pair<'_>]) -> HashSet<String> {
        pairs.iter().map(|p| p.key.clone()).collect()
    }

    fn file(path: &str) -> ScannedEntry {
        ScannedEntry {
            relative: PathBuf::from(path),
            kind: EntryKind::File,
            size: 1,
            modified: None,
            problem: None,
            excluded_by: None,
        }
    }

    fn manifest(paths: &[&str]) -> Manifest {
        Manifest { entries: paths.iter().map(|p| file(p)).collect(), ..Default::default() }
    }

    fn report(comparison_type: ComparisonType, records: Vec<ResultRecord>) -> ComparisonReport {
        let summary = Summary::from_records(&records, 0);
        ComparisonReport {
            comparison_type,
            left_root: PathBuf::from("L").join("root").display().to_string(),
            right_root: PathBuf::from("R").display().to_string(),
            options: CompareOptions::default(),
            started_at_ms: 0,
            outcome: Outcome::Completed,
            summary,
            duration_ms: 0,
            records,
        }
    }

    fn present() -> Option<EntryInfo> {
        Some(EntryInfo { kind: EntryKind::File, size: Some(1), modified_ms: None, sha256: None })
    }

    fn result(path: &str, left: Option<EntryInfo>, right: Option<EntryInfo>, notes: Vec<Note>) -> ResultRecord {
        ResultRecord {
            relative_path: path.into(),
            status: ComparisonStatus::Identical,
            reason: Reason::ContentVerified,
            notes,
            left,
            right,
        }
    }

    #[test]
    fn entry_path_rebuilds_full_paths_per_side() {
        let records = vec![
            result("a/b.txt", present(), present(), Vec::new()),
            result(
                "Docs/Read.md",
                present(),
                present(),
                vec![Note::NameCaseDiffers { right_name: "docs/read.md".into() }],
            ),
            result("only-left.txt", present(), None, Vec::new()),
            result(ROOT_DISPLAY_PATH, present(), None, Vec::new()),
        ];
        let report = report(ComparisonType::Folder, records);
        let left_root = PathBuf::from("L").join("root");
        assert_eq!(report.entry_path(0, Side::Left), Some(left_root.join("a").join("b.txt")));
        assert_eq!(report.entry_path(0, Side::Right), Some(PathBuf::from("R").join("a").join("b.txt")));
        assert_eq!(report.entry_path(1, Side::Left), Some(left_root.join("Docs").join("Read.md")));
        assert_eq!(report.entry_path(1, Side::Right), Some(PathBuf::from("R").join("docs").join("read.md")));
        assert_eq!(report.entry_path(2, Side::Right), None);
        assert_eq!(report.entry_path(3, Side::Left), Some(left_root));
        assert_eq!(report.entry_path(99, Side::Left), None);
    }

    #[test]
    fn entry_path_of_a_file_comparison_is_the_selected_file() {
        let report = report(ComparisonType::File, vec![result("b.txt", present(), present(), Vec::new())]);
        assert_eq!(report.entry_path(0, Side::Right), Some(PathBuf::from("R")));
    }

    #[test]
    fn display_path_uses_forward_slashes() {
        let relative: PathBuf = ["a", "b", "c.txt"].iter().collect();
        assert_eq!(display_path(&relative), "a/b/c.txt");
    }

    #[test]
    fn sensitive_policy_keeps_case_variants_apart_and_notes_them() {
        let (left, right) = (manifest(&["Report.pdf"]), manifest(&["report.pdf"]));
        let pairs = pair_entries(&left, &right, CasePolicy::Sensitive);
        assert_eq!(pairs.len(), 2);
        assert!(pairs.iter().all(|p| p.only_side().is_some()));
        assert!(pairs.iter().all(|p| matches!(p.notes.as_slice(), [Note::CaseOnlyCounterpart { .. }])));
    }

    #[test]
    fn insensitive_policy_pairs_case_variants_and_notes_spelling() {
        let (left, right) = (manifest(&["Report.pdf"]), manifest(&["report.pdf"]));
        let pairs = pair_entries(&left, &right, CasePolicy::Insensitive);
        assert_eq!(pairs.len(), 1);
        assert!(pairs[0].left.is_some() && pairs[0].right.is_some());
        assert_eq!(pairs[0].relative_path, "Report.pdf");
        assert_eq!(pairs[0].notes, vec![Note::NameCaseDiffers { right_name: "report.pdf".into() }]);
    }

    #[test]
    fn insensitive_policy_reports_collisions_instead_of_guessing() {
        let (left, right) = (manifest(&["A.txt", "a.txt"]), manifest(&["a.txt"]));
        let pairs = pair_entries(&left, &right, CasePolicy::Insensitive);
        assert_eq!(pairs.len(), 3);
        assert!(pairs.iter().all(|p| p.collision == Some(Side::Left)));
        assert_eq!(unique_keys(&pairs).len(), 1);
    }

    #[test]
    fn same_name_in_different_folders_is_not_confused() {
        let (left, right) = (manifest(&["a/x.txt", "b/x.txt"]), manifest(&["a/x.txt"]));
        let pairs = pair_entries(&left, &right, CasePolicy::Sensitive);
        assert_eq!(pairs.len(), 2);
        let only_left: Vec<_> = pairs.iter().filter(|p| p.right.is_none()).map(|p| p.relative_path.as_str()).collect();
        assert_eq!(only_left, vec!["b/x.txt"]);
    }

    #[test]
    fn entries_under_a_folder_the_other_side_could_not_list_are_flagged() {
        let left = manifest(&["docs/a.txt", "top.txt"]);
        let mut right = Manifest {
            entries: vec![ScannedEntry {
                relative: PathBuf::from("docs"),
                kind: EntryKind::Directory,
                size: 0,
                modified: None,
                problem: Some(EntryProblem {
                    problem: crate::model::IoProblem::PermissionDenied,
                    message: "denied".into(),
                }),
                excluded_by: None,
            }],
            ..Default::default()
        };
        right.entries.push(file("other.txt"));
        let pairs = pair_entries(&left, &right, CasePolicy::Sensitive);
        let flagged: Vec<_> =
            pairs.iter().filter(|p| p.other_side_unlisted.is_some()).map(|p| p.relative_path.as_str()).collect();
        assert_eq!(flagged, vec!["docs/a.txt"]);
    }

    #[test]
    fn ancestor_keys_include_root() {
        assert_eq!(ancestor_keys("a/b/c").collect::<Vec<_>>(), vec!["", "a", "a/b"]);
        assert_eq!(ancestor_keys("top").collect::<Vec<_>>(), vec![""]);
    }
}
