//! Every sentence that explains a result or a whole comparison. The interface and the reports both
//! use these, so a report can never say something different from what was shown on screen.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::model::{
    ComparisonReport, ComparisonStatus, ComparisonType, IoProblem, Note, Outcome, Preset, Reason, Side, Summary,
};

impl ComparisonStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Identical => "Identical",
            Self::Different => "Different",
            Self::OnlyLeft => "Only left",
            Self::OnlyRight => "Only right",
            Self::UnableToCompare => "Unable to compare",
            Self::Skipped => "Skipped",
            Self::Excluded => "Excluded",
        }
    }
}

impl Preset {
    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General comparison",
            Self::Backup => "Backup verification",
            Self::Developer => "Developer project",
        }
    }
}

fn side(side: Side) -> &'static str {
    match side {
        Side::Left => "left",
        Side::Right => "right",
    }
}

fn problem(problem: IoProblem) -> &'static str {
    match problem {
        IoProblem::PermissionDenied => "permission denied",
        IoProblem::NotFound => "disappeared during the comparison",
        IoProblem::InUse => "in use by another program",
        IoProblem::Other => "read error",
    }
}

/// A failed file operation in words: the common causes by name, anything else as the operating
/// system words it, without the "(os error N)" suffix.
pub fn describe_io_error(error: &std::io::Error) -> String {
    match IoProblem::classify(error) {
        IoProblem::Other => {
            let text = error.to_string();
            match text.rfind(" (os error ") {
                Some(at) => text[..at].trim_end_matches('.').to_owned(),
                None => text,
            }
        }
        known => problem(known).to_owned(),
    }
}

impl Reason {
    /// One line explaining a record's status.
    pub fn describe(&self, status: ComparisonStatus) -> String {
        match self {
            Self::ContentVerified => "Same content (SHA-256 verified)".into(),
            Self::SizeDiffers => "Different size".into(),
            Self::ContentDiffers => "Same size, different content".into(),
            Self::KindDiffers => "File on one side, folder on the other".into(),
            Self::Missing if status == ComparisonStatus::OnlyLeft => "Not in the right location".into(),
            Self::Missing => "Not in the left location".into(),
            Self::Io { side: s, problem: p, message } => {
                let detail = if *p == IoProblem::Other { format!(": {message}") } else { String::new() };
                format!("Could not read the {} file — {}{detail}", side(*s), problem(*p))
            }
            Self::FolderUnreadable { side: s, problem: p, .. } => {
                format!("The {} folder could not be listed — {}", side(*s), problem(*p))
            }
            Self::ChangedDuringComparison { side: s } => {
                format!("The {} file changed while it was being compared", side(*s))
            }
            Self::CaseCollision { side: s } => format!("Several {} names differ only by letter case", side(*s)),
            Self::Cancelled => "Not checked — the comparison was cancelled".into(),
            Self::Symlink => "Symbolic link — not followed".into(),
            Self::SpecialEntry => "Special system entry — not compared".into(),
            Self::Excluded { rule } => format!("Excluded by the rule “{rule}” — not compared"),
        }
    }

    /// The operating system's own message, for reasons caused by an I/O failure.
    pub fn system_message(&self) -> Option<&str> {
        match self {
            Self::Io { message, .. } | Self::FolderUnreadable { message, .. } => Some(message),
            _ => None,
        }
    }
}

impl Note {
    pub fn describe(&self) -> String {
        match self {
            Self::ModifiedTimeDiffers => "Modification times differ".into(),
            Self::NameCaseDiffers { right_name } => format!("Spelled “{right_name}” on the right"),
            Self::CaseOnlyCounterpart { other_path } => format!("Differs only in letter case from “{other_path}”"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum VerdictTone {
    Identical,
    Different,
    Unable,
    Neutral,
}

/// The one-sentence answer to "do these match?". A partial or failed run is never described as a match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Verdict {
    pub tone: VerdictTone,
    pub text: String,
}

impl ComparisonReport {
    pub fn verdict(&self) -> Verdict {
        verdict(self.comparison_type, &self.outcome, &self.summary, self.options.preset)
    }

    /// "left-name and right-name", from the last component of each selected location.
    pub fn title(&self) -> String {
        format!("{} and {}", base_name(&self.left_root), base_name(&self.right_root))
    }
}

fn base_name(path: &str) -> &str {
    let trimmed = path.trim_end_matches(['/', '\\']);
    match trimmed.rsplit(['/', '\\']).next() {
        Some(name) if !name.is_empty() => name,
        _ if !trimmed.is_empty() => trimmed,
        _ => path,
    }
}

pub fn verdict(kind: ComparisonType, outcome: &Outcome, s: &Summary, preset: Preset) -> Verdict {
    use VerdictTone::*;
    let say = |tone, text: String| Verdict { tone, text };
    // Backup wording names the sides: left is the original, right is the backup.
    let backup = preset == Preset::Backup && kind == ComparisonType::Folder;

    match outcome {
        Outcome::Failed { message } => return say(Unable, format!("Comparison failed. {message}")),
        Outcome::Cancelled if backup => {
            return say(
                Different,
                "Cancelled. The backup has not been fully verified: files that were not checked are listed \
                 as unable to compare."
                    .into(),
            );
        }
        Outcome::Cancelled => {
            return say(
                Different,
                "Cancelled. These results are incomplete: files that were not checked are listed as unable \
                 to compare."
                    .into(),
            );
        }
        Outcome::Completed => {}
    }

    if kind == ComparisonType::File {
        return if s.identical == 1 {
            say(Identical, "The files are identical. Contents verified with SHA-256.".into())
        } else if s.different == 1 {
            say(Different, "The files are different.".into())
        } else {
            say(Unable, "The files could not be compared.".into())
        };
    }

    let found = problems(s, backup);
    if !found.is_empty() {
        let errors = s.unable_to_compare + s.folders_unreadable > 0;
        let lead = if backup { "The backup does not match the original" } else { "Not everything matches" };
        return say(if errors { Unable } else { Different }, format!("{lead}: {}.", found.join(", ")));
    }

    let excluded = s.excluded_files + s.excluded_folders;
    if s.identical == 0 {
        let text = if excluded > 0 {
            "No files were compared: everything found was excluded.".to_owned()
        } else if backup {
            format!("The original folder is empty.{}", backup_extras(s))
        } else {
            "Both folders are empty.".to_owned()
        };
        return say(Neutral, text);
    }
    let mut text = if backup {
        format!(
            "The backup matches the original: all {} present with identical contents. Verified with SHA-256.{}",
            plural(s.identical, "file is", "files are"),
            backup_extras(s)
        )
    } else {
        format!("All {}. Contents verified with SHA-256.", plural(s.identical, "file matches", "files match"))
    };
    if excluded > 0 {
        text.push_str(&format!(" {} not compared.", plural(excluded, "excluded item was", "excluded items were")));
    }
    say(Identical, text)
}

/// Problems in order of severity, phrased for the verdict line. Errors come first.
fn problems(s: &Summary, backup: bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut add = |n: u32, text: String| {
        if n > 0 {
            found.push(text);
        }
    };
    add(s.unable_to_compare, format!("{} could not be compared", plural(s.unable_to_compare, "file", "files")));
    add(s.folders_unreadable, format!("{} could not be listed", plural(s.folders_unreadable, "folder", "folders")));
    add(s.different, format!("{} different", count(s.different)));
    if backup {
        add(s.only_left, format!("{} missing from the backup", count(s.only_left)));
        let folders = plural(s.folders_only_left, "folder", "folders");
        add(s.folders_only_left, format!("{folders} missing from the backup"));
        add(s.skipped, format!("{} skipped and not verified", count(s.skipped)));
    } else {
        add(s.only_left, format!("{} only on the left", count(s.only_left)));
        add(s.only_right, format!("{} only on the right", count(s.only_right)));
        let left = plural(s.folders_only_left, "folder", "folders");
        add(s.folders_only_left, format!("{left} only on the left"));
        let right = plural(s.folders_only_right, "folder", "folders");
        add(s.folders_only_right, format!("{right} only on the right"));
        add(s.skipped, format!("{} skipped", count(s.skipped)));
    }
    found
}

/// Files and folders that exist only in the backup. Not a failure of the backup, but worth knowing.
fn backup_extras(s: &Summary) -> String {
    let parts: Vec<String> = [(s.only_right, "file", "files"), (s.folders_only_right, "folder", "folders")]
        .into_iter()
        .filter(|(n, ..)| *n > 0)
        .map(|(n, one, many)| plural(n, one, many))
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!(" The backup also contains {} not in the original.", parts.join(" and "))
    }
}

/// `1,234,567`.
pub(crate) fn count(n: impl Into<u64>) -> String {
    let digits = n.into().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub(crate) fn plural(n: u32, one: &str, many: &str) -> String {
    format!("{} {}", count(n), if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(f: impl FnOnce(&mut Summary)) -> Summary {
        let mut s = Summary::default();
        f(&mut s);
        s
    }

    fn folder(outcome: &Outcome, s: &Summary, preset: Preset) -> Verdict {
        verdict(ComparisonType::Folder, outcome, s, preset)
    }

    #[test]
    fn io_errors_are_named_without_codes() {
        use std::io::{Error, ErrorKind};
        assert_eq!(describe_io_error(&Error::from(ErrorKind::PermissionDenied)), "permission denied");
        assert_eq!(describe_io_error(&Error::other("disk on fire")), "disk on fire");
        #[cfg(windows)]
        assert_eq!(describe_io_error(&Error::from_raw_os_error(21)), "The device is not ready");
    }

    #[test]
    fn counts_use_thousands_separators() {
        assert_eq!(count(0u32), "0");
        assert_eq!(count(999u32), "999");
        assert_eq!(count(1000u32), "1,000");
        assert_eq!(count(1_234_567u32), "1,234,567");
    }

    #[test]
    fn an_incomplete_run_is_never_called_a_match() {
        let all_identical = summary(|s| s.identical = 10);
        for preset in [Preset::General, Preset::Backup, Preset::Developer] {
            let v = folder(&Outcome::Cancelled, &all_identical, preset);
            assert_eq!(v.tone, VerdictTone::Different);
            assert!(v.text.starts_with("Cancelled."), "{}", v.text);
            let v = folder(&Outcome::Failed { message: "x".into() }, &all_identical, preset);
            assert_eq!(v.tone, VerdictTone::Unable);
        }
    }

    #[test]
    fn a_complete_match_mentions_exclusions() {
        let v = folder(&Outcome::Completed, &summary(|s| s.identical = 1200), Preset::General);
        assert_eq!(v.text, "All 1,200 files match. Contents verified with SHA-256.");
        let v = folder(
            &Outcome::Completed,
            &summary(|s| {
                s.identical = 3;
                s.excluded_folders = 2;
            }),
            Preset::Developer,
        );
        assert_eq!(v.tone, VerdictTone::Identical);
        assert_eq!(v.text, "All 3 files match. Contents verified with SHA-256. 2 excluded items were not compared.");
    }

    #[test]
    fn backup_wording_treats_extra_files_as_information_not_failure() {
        let s = summary(|s| {
            s.identical = 5;
            s.only_right = 2;
            s.folders_only_right = 1;
        });
        let v = folder(&Outcome::Completed, &s, Preset::Backup);
        assert_eq!(v.tone, VerdictTone::Identical);
        assert_eq!(
            v.text,
            "The backup matches the original: all 5 files are present with identical contents. Verified with \
             SHA-256. The backup also contains 2 files and 1 folder not in the original."
        );
        // The same results are a mismatch for a general comparison.
        assert_eq!(folder(&Outcome::Completed, &s, Preset::General).tone, VerdictTone::Different);
    }

    #[test]
    fn backup_wording_names_missing_files() {
        let s = summary(|s| {
            s.identical = 5;
            s.only_left = 3;
            s.unable_to_compare = 1;
        });
        let v = folder(&Outcome::Completed, &s, Preset::Backup);
        assert_eq!(v.tone, VerdictTone::Unable);
        assert_eq!(
            v.text,
            "The backup does not match the original: 1 file could not be compared, 3 missing from the backup."
        );
    }

    #[test]
    fn everything_excluded_is_not_called_empty() {
        let v = folder(&Outcome::Completed, &summary(|s| s.excluded_files = 4), Preset::General);
        assert_eq!(v.text, "No files were compared: everything found was excluded.");
    }

    #[test]
    fn titles_use_the_last_component_of_each_location() {
        assert_eq!(base_name("C:\\Users\\me\\Photos\\"), "Photos");
        assert_eq!(base_name("/home/me/backup"), "backup");
        assert_eq!(base_name("/"), "/");
        assert_eq!(base_name("C:\\"), "C:");
    }
}
