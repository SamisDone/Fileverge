use crate::model::{ComparisonStatus, Note, ResultRecord, Summary};

impl Summary {
    /// Counts are derived from the records so they can never disagree with them (PRD FR-05).
    pub fn from_records(records: &[ResultRecord], bytes_hashed: u64) -> Self {
        let mut summary = Summary { bytes_hashed, ..Default::default() };
        for record in records {
            if record.status == ComparisonStatus::Excluded {
                if record.is_directory() {
                    summary.excluded_folders += 1;
                } else {
                    summary.excluded_files += 1;
                }
                continue;
            }
            if record.is_directory() {
                match record.status {
                    ComparisonStatus::OnlyLeft => summary.folders_only_left += 1,
                    ComparisonStatus::OnlyRight => summary.folders_only_right += 1,
                    ComparisonStatus::UnableToCompare => summary.folders_unreadable += 1,
                    // Folders present on both sides produce no record; other statuses cannot occur.
                    _ => {}
                }
                continue;
            }
            summary.files_examined += 1;
            match record.status {
                ComparisonStatus::Identical => {
                    summary.identical += 1;
                    if record.notes.contains(&Note::ModifiedTimeDiffers) {
                        summary.identical_with_metadata_differences += 1;
                    }
                }
                ComparisonStatus::Different => summary.different += 1,
                ComparisonStatus::OnlyLeft => summary.only_left += 1,
                ComparisonStatus::OnlyRight => summary.only_right += 1,
                ComparisonStatus::UnableToCompare => summary.unable_to_compare += 1,
                ComparisonStatus::Skipped => summary.skipped += 1,
                ComparisonStatus::Excluded => unreachable!("counted above"),
            }
        }
        summary
    }
}
