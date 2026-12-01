//! Filtering, searching and sorting a finished comparison's records for display (PRD FR-06).
//!
//! A [`ResultView`] is an ordered list of indices into the report's records, so large result sets
//! are never copied and the frontend only ever fetches the rows it shows.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::model::{ComparisonStatus, EntryInfo, ResultRecord};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SortKey {
    /// File name (last path component), ignoring letter case.
    Name,
    /// Relative path, in the order the engine produced.
    Path,
    /// Statuses that need attention first: unable, different, only left, only right, skipped,
    /// excluded, identical.
    Status,
    LeftSize,
    RightSize,
    LeftModified,
    RightModified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SortDirection {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResultQuery {
    /// Statuses to include. Empty includes every status.
    pub statuses: Vec<ComparisonStatus>,
    /// Every whitespace-separated term must appear in the relative path, ignoring letter case.
    /// Backslashes match forward slashes, so Windows-style paths can be pasted.
    pub search: String,
    pub sort: SortKey,
    pub direction: SortDirection,
}

/// Records per status among those matching the search, before the status filter is applied.
/// Field names match [`ComparisonStatus`] so the frontend can index by status.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StatusCounts {
    pub identical: u32,
    pub different: u32,
    pub only_left: u32,
    pub only_right: u32,
    pub unable_to_compare: u32,
    pub skipped: u32,
    pub excluded: u32,
}

impl StatusCounts {
    fn add(&mut self, status: ComparisonStatus) {
        let count = match status {
            ComparisonStatus::Identical => &mut self.identical,
            ComparisonStatus::Different => &mut self.different,
            ComparisonStatus::OnlyLeft => &mut self.only_left,
            ComparisonStatus::OnlyRight => &mut self.only_right,
            ComparisonStatus::UnableToCompare => &mut self.unable_to_compare,
            ComparisonStatus::Skipped => &mut self.skipped,
            ComparisonStatus::Excluded => &mut self.excluded,
        };
        *count += 1;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultView {
    /// Indices into the report's records, in display order.
    pub indices: Vec<u32>,
    pub counts: StatusCounts,
}

impl ResultView {
    pub fn new(records: &[ResultRecord], query: &ResultQuery) -> Self {
        let terms: Vec<String> =
            query.search.split_whitespace().map(|term| term.replace('\\', "/").to_lowercase()).collect();
        let mut counts = StatusCounts::default();
        let mut indices = Vec::new();
        for (index, record) in records.iter().enumerate() {
            if !terms.is_empty() {
                let path = record.relative_path.to_lowercase();
                if !terms.iter().all(|term| path.contains(term.as_str())) {
                    continue;
                }
            }
            counts.add(record.status);
            if query.statuses.is_empty() || query.statuses.contains(&record.status) {
                indices.push(u32::try_from(index).unwrap_or(u32::MAX));
            }
        }
        sort(&mut indices, records, query.sort, query.direction);
        Self { indices, counts }
    }
}

fn sort(indices: &mut [u32], records: &[ResultRecord], key: SortKey, direction: SortDirection) {
    let record = |i: u32| &records[i as usize];
    match key {
        // Records already arrive in path order.
        SortKey::Path => {}
        SortKey::Name => indices.sort_by_cached_key(|&i| file_name(&record(i).relative_path).to_lowercase()),
        SortKey::Status => indices.sort_by_key(|&i| attention_rank(record(i).status)),
        SortKey::LeftSize => sort_present_first(indices, |i| record(i).left.as_ref().and_then(|e| e.size), direction),
        SortKey::RightSize => {
            sort_present_first(indices, |i| record(i).right.as_ref().and_then(|e| e.size), direction);
        }
        SortKey::LeftModified => sort_present_first(indices, |i| modified(record(i).left.as_ref()), direction),
        SortKey::RightModified => sort_present_first(indices, |i| modified(record(i).right.as_ref()), direction),
    }
    let present_first =
        matches!(key, SortKey::LeftSize | SortKey::RightSize | SortKey::LeftModified | SortKey::RightModified);
    if direction == SortDirection::Descending && !present_first {
        indices.reverse();
    }
}

/// Sorts by a value that some records lack. Records without one go last in either direction,
/// in path order, so blanks never crowd out the rows being looked for.
fn sort_present_first<K: Ord>(indices: &mut [u32], key: impl Fn(u32) -> Option<K>, direction: SortDirection) {
    indices.sort_by(|&a, &b| match (key(a), key(b)) {
        (Some(x), Some(y)) => {
            let order = x.cmp(&y);
            let order = if direction == SortDirection::Descending { order.reverse() } else { order };
            order.then(a.cmp(&b))
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.cmp(&b),
    });
}

fn modified(entry: Option<&EntryInfo>) -> Option<i64> {
    entry.and_then(|e| e.modified_ms)
}

fn file_name(relative_path: &str) -> &str {
    relative_path.rsplit('/').next().unwrap_or(relative_path)
}

fn attention_rank(status: ComparisonStatus) -> u8 {
    match status {
        ComparisonStatus::UnableToCompare => 0,
        ComparisonStatus::Different => 1,
        ComparisonStatus::OnlyLeft => 2,
        ComparisonStatus::OnlyRight => 3,
        ComparisonStatus::Skipped => 4,
        ComparisonStatus::Excluded => 5,
        ComparisonStatus::Identical => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{EntryKind, Reason};

    fn file(size: u64, modified_ms: i64) -> Option<EntryInfo> {
        Some(EntryInfo { kind: EntryKind::File, size: Some(size), modified_ms: Some(modified_ms), sha256: None })
    }

    fn record(path: &str, status: ComparisonStatus, left: Option<EntryInfo>, right: Option<EntryInfo>) -> ResultRecord {
        ResultRecord { relative_path: path.into(), status, reason: Reason::Missing, notes: Vec::new(), left, right }
    }

    /// Path-ordered, as the engine produces them.
    fn records() -> Vec<ResultRecord> {
        use ComparisonStatus::*;
        vec![
            record("a/zeta.txt", Identical, file(10, 100), file(10, 100)), // 0
            record("a/Beta.TXT", Different, file(30, 300), file(5, 200)),  // 1
            record("b/alpha.md", OnlyLeft, file(20, 50), None),            // 2
            record("b/gamma.txt", OnlyRight, None, file(40, 400)),         // 3
            record("c/delta.bin", UnableToCompare, file(10, 10), file(10, 10)), // 4
        ]
    }

    fn query(statuses: &[ComparisonStatus], search: &str, sort: SortKey, direction: SortDirection) -> ResultQuery {
        ResultQuery { statuses: statuses.to_vec(), search: search.into(), sort, direction }
    }

    fn indices(statuses: &[ComparisonStatus], search: &str, sort: SortKey, direction: SortDirection) -> Vec<u32> {
        ResultView::new(&records(), &query(statuses, search, sort, direction)).indices
    }

    use SortDirection::{Ascending, Descending};

    #[test]
    fn default_query_keeps_path_order() {
        assert_eq!(indices(&[], "", SortKey::Path, Ascending), vec![0, 1, 2, 3, 4]);
        assert_eq!(indices(&[], "", SortKey::Path, Descending), vec![4, 3, 2, 1, 0]);
    }

    #[test]
    fn filters_by_any_of_the_given_statuses() {
        use ComparisonStatus::*;
        assert_eq!(indices(&[OnlyLeft, OnlyRight], "", SortKey::Path, Ascending), vec![2, 3]);
        assert_eq!(indices(&[Skipped], "", SortKey::Path, Ascending), Vec::<u32>::new());
    }

    #[test]
    fn search_matches_every_term_ignoring_case_and_slash_style() {
        assert_eq!(indices(&[], "TXT", SortKey::Path, Ascending), vec![0, 1, 3]);
        assert_eq!(indices(&[], "a\\BETA", SortKey::Path, Ascending), vec![1]);
        assert_eq!(indices(&[], " b/  txt ", SortKey::Path, Ascending), vec![3]);
        assert_eq!(indices(&[], "nothing", SortKey::Path, Ascending), Vec::<u32>::new());
    }

    #[test]
    fn counts_reflect_the_search_but_not_the_status_filter() {
        let view = ResultView::new(&records(), &query(&[ComparisonStatus::Identical], "txt", SortKey::Path, Ascending));
        assert_eq!(view.indices, vec![0]);
        assert_eq!(view.counts, StatusCounts { identical: 1, different: 1, only_right: 1, ..StatusCounts::default() });
    }

    #[test]
    fn sorts_by_file_name_ignoring_case() {
        // alpha, Beta, delta, gamma, zeta
        assert_eq!(indices(&[], "", SortKey::Name, Ascending), vec![2, 1, 4, 3, 0]);
        assert_eq!(indices(&[], "", SortKey::Name, Descending), vec![0, 3, 4, 1, 2]);
    }

    #[test]
    fn status_sort_puts_problems_first() {
        assert_eq!(indices(&[], "", SortKey::Status, Ascending), vec![4, 1, 2, 3, 0]);
        assert_eq!(indices(&[], "", SortKey::Status, Descending), vec![0, 3, 2, 1, 4]);
    }

    #[test]
    fn size_sort_keeps_missing_sizes_last_in_both_directions() {
        // Left sizes: 0→10, 1→30, 2→20, 3→none, 4→10 (ties stay in path order).
        assert_eq!(indices(&[], "", SortKey::LeftSize, Ascending), vec![0, 4, 2, 1, 3]);
        assert_eq!(indices(&[], "", SortKey::LeftSize, Descending), vec![1, 2, 0, 4, 3]);
        // Right sizes: 0→10, 1→5, 2→none, 3→40, 4→10.
        assert_eq!(indices(&[], "", SortKey::RightSize, Ascending), vec![1, 0, 4, 3, 2]);
    }

    #[test]
    fn modified_sort_keeps_missing_times_last() {
        assert_eq!(indices(&[], "", SortKey::LeftModified, Descending), vec![1, 0, 2, 4, 3]);
        assert_eq!(indices(&[], "", SortKey::RightModified, Ascending), vec![4, 0, 1, 3, 2]);
    }
}
