//! End-to-end classification tests against real temporary folders (PRD §18.1, §18.4).
//! Every expected status is spelled out explicitly.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use fileverge_engine::*;
use tempfile::TempDir;

struct Fixture {
    left: TempDir,
    right: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self { left: tempfile::tempdir().unwrap(), right: tempfile::tempdir().unwrap() }
    }

    fn root(&self, side: Side) -> &Path {
        match side {
            Side::Left => self.left.path(),
            Side::Right => self.right.path(),
        }
    }

    fn write(&self, side: Side, relative: &str, contents: &[u8]) -> PathBuf {
        let path = self.root(side).join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contents).unwrap();
        path
    }

    fn both(&self, relative: &str, contents: &[u8]) {
        self.write(Side::Left, relative, contents);
        self.write(Side::Right, relative, contents);
    }

    fn mkdir(&self, side: Side, relative: &str) {
        fs::create_dir_all(self.root(side).join(relative)).unwrap();
    }

    fn run(&self) -> ComparisonReport {
        self.run_with(&CompareOptions::default(), &CancelToken::new(), &|_| {})
    }

    fn run_with(
        &self,
        options: &CompareOptions,
        cancel: &CancelToken,
        progress: &(dyn Fn(Progress) + Sync),
    ) -> ComparisonReport {
        let report = run_comparison(self.left.path(), self.right.path(), options, cancel, progress).unwrap();
        assert_invariants(&report);
        report
    }
}

/// Properties that must hold for every report, whatever the input.
fn assert_invariants(report: &ComparisonReport) {
    assert_eq!(report.summary, Summary::from_records(&report.records, report.summary.bytes_hashed));
    for record in &report.records {
        let hash = |e: &Option<EntryInfo>| e.as_ref().and_then(|e| e.sha256.clone());
        if record.status == ComparisonStatus::Identical {
            // Nothing is identical unless both sides were fully hashed and matched.
            assert!(hash(&record.left).is_some(), "{record:?}");
            assert_eq!(hash(&record.left), hash(&record.right), "{record:?}");
            assert_eq!(record.reason, Reason::ContentVerified);
        }
        if record.reason == Reason::Cancelled {
            assert_eq!(record.status, ComparisonStatus::UnableToCompare);
            assert!(matches!(report.outcome, Outcome::Cancelled));
        }
    }
}

fn by_path(report: &ComparisonReport) -> BTreeMap<&str, (ComparisonStatus, &Reason)> {
    report.records.iter().map(|r| (r.relative_path.as_str(), (r.status, &r.reason))).collect()
}

fn record<'a>(report: &'a ComparisonReport, path: &str) -> &'a ResultRecord {
    report.records.iter().find(|r| r.relative_path == path).unwrap_or_else(|| panic!("no record for {path}"))
}

fn set_modified(path: &Path, time: SystemTime) {
    File::options().write(true).open(path).unwrap().set_modified(time).unwrap();
}

use ComparisonStatus::*;

#[test]
fn classifies_the_standard_fixture() {
    let f = Fixture::new();
    f.both("same.txt", b"hello");
    f.both("empty.txt", b"");
    f.write(Side::Left, "same_size.txt", b"aaaa");
    f.write(Side::Right, "same_size.txt", b"aaab");
    f.write(Side::Left, "size.txt", b"a");
    f.write(Side::Right, "size.txt", b"ab");
    f.write(Side::Left, "only_left.txt", b"x");
    f.write(Side::Right, "only_right.txt", b"x");
    f.both("nested/deep/x/y/file.bin", &[0, 1, 2, 255]);
    f.both("dup/a/name.txt", b"one");
    f.write(Side::Left, "dup/b/name.txt", b"two");
    f.write(Side::Right, "dup/b/name.txt", b"TWO");
    f.both("résumé ✓/日本語.txt", "ünïcødé".as_bytes());
    f.write(Side::Left, "thing", b"a file");
    f.write(Side::Right, "thing/inner.txt", b"in a folder");
    f.mkdir(Side::Left, "empty_dir_left");
    f.mkdir(Side::Left, "shared_empty_dir");
    f.mkdir(Side::Right, "shared_empty_dir");

    let report = f.run();
    assert_eq!(report.outcome, Outcome::Completed);
    assert_eq!(report.comparison_type, ComparisonType::Folder);

    let expected: BTreeMap<&str, (ComparisonStatus, Reason)> = [
        ("dup/a/name.txt", (Identical, Reason::ContentVerified)),
        ("dup/b/name.txt", (Different, Reason::ContentDiffers)),
        ("empty.txt", (Identical, Reason::ContentVerified)),
        ("empty_dir_left", (OnlyLeft, Reason::Missing)),
        ("nested/deep/x/y/file.bin", (Identical, Reason::ContentVerified)),
        ("only_left.txt", (OnlyLeft, Reason::Missing)),
        ("only_right.txt", (OnlyRight, Reason::Missing)),
        ("résumé ✓/日本語.txt", (Identical, Reason::ContentVerified)),
        ("same.txt", (Identical, Reason::ContentVerified)),
        ("same_size.txt", (Different, Reason::ContentDiffers)),
        ("size.txt", (Different, Reason::SizeDiffers)),
        ("thing", (Different, Reason::KindDiffers)),
        ("thing/inner.txt", (OnlyRight, Reason::Missing)),
    ]
    .into_iter()
    .collect();
    let actual: BTreeMap<&str, (ComparisonStatus, Reason)> =
        by_path(&report).into_iter().map(|(p, (s, r))| (p, (s, r.clone()))).collect();
    assert_eq!(actual, expected);

    assert_eq!(
        report.summary,
        Summary {
            files_examined: 12,
            identical: 5,
            different: 4,
            only_left: 1,
            only_right: 2,
            unable_to_compare: 0,
            skipped: 0,
            excluded_files: 0,
            excluded_folders: 0,
            identical_with_metadata_differences: 0,
            folders_only_left: 1,
            folders_only_right: 0,
            folders_unreadable: 0,
            // Hashed: same(5)+same_size(4)+file.bin(4)+dup/a(3)+dup/b(3)+unicode, both sides each.
            bytes_hashed: 2 * (5 + 4 + 4 + 3 + 3 + "ünïcødé".len() as u64),
        }
    );

    // Sizes differ, so no hashing happened and no hash is claimed.
    let size = record(&report, "size.txt");
    assert!(size.left.as_ref().unwrap().sha256.is_none() && size.right.as_ref().unwrap().sha256.is_none());
    assert_eq!(
        record(&report, "empty.txt").left.as_ref().unwrap().sha256.as_deref(),
        Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    );
}

#[test]
fn excluded_entries_are_reported_and_their_folders_never_entered() {
    let f = Fixture::new();
    f.both("src/main.rs", b"fn main() {}");
    f.write(Side::Left, "node_modules/pkg/index.js", b"left");
    f.write(Side::Right, "node_modules/pkg/index.js", b"right, and longer");
    f.write(Side::Left, "web/node_modules/a.js", b"only left");
    f.write(Side::Left, "logs/today.log", b"x");
    f.write(Side::Right, "logs/today.log", b"different size");
    f.both("build", b"a file named build is not a folder");
    f.write(Side::Left, "docs/site/out.html", b"anchored rule");
    f.both("site/keep.txt", b"not under docs, so not excluded");

    let options = CompareOptions {
        preset: Preset::Developer,
        exclusions: vec!["node_modules/".into(), "*.log".into(), "build/".into(), "/docs/site".into()],
        ..CompareOptions::default()
    };
    let report = f.run_with(&options, &CancelToken::new(), &|_| {});
    let excluded = |rule: &str| (Excluded, Reason::Excluded { rule: rule.into() });

    let expected: BTreeMap<&str, (ComparisonStatus, Reason)> = [
        ("build", (Identical, Reason::ContentVerified)),
        ("docs", (OnlyLeft, Reason::Missing)),
        ("docs/site", excluded("/docs/site")),
        ("logs/today.log", excluded("*.log")),
        ("node_modules", excluded("node_modules/")),
        ("site/keep.txt", (Identical, Reason::ContentVerified)),
        ("src/main.rs", (Identical, Reason::ContentVerified)),
        ("web", (OnlyLeft, Reason::Missing)),
        ("web/node_modules", excluded("node_modules/")),
    ]
    .into_iter()
    .collect();
    let actual: BTreeMap<&str, (ComparisonStatus, Reason)> =
        by_path(&report).into_iter().map(|(p, (s, r))| (p, (s, r.clone()))).collect();
    assert_eq!(actual, expected, "nothing inside an excluded folder is listed");

    assert_eq!(report.summary.excluded_folders, 3);
    assert_eq!(report.summary.excluded_files, 1);
    assert_eq!(report.summary.files_examined, 3, "excluded entries are not counted as examined");
    assert_eq!(report.options.preset, Preset::Developer);
    // `docs` and `web` hold only excluded entries on the left, so they exist only there.
    assert_eq!(report.verdict().text, "Not everything matches: 2 folders only on the left.");
}

#[test]
fn exclusions_follow_the_case_policy_on_both_sides() {
    let f = Fixture::new();
    f.write(Side::Left, "Cache/a.bin", b"1");
    f.write(Side::Right, "cache/a.bin", b"22");
    let options = CompareOptions {
        case_policy: CasePolicy::Insensitive,
        exclusions: vec!["CACHE/".into()],
        ..CompareOptions::default()
    };
    let report = f.run_with(&options, &CancelToken::new(), &|_| {});
    assert_eq!(report.records.len(), 1);
    assert_eq!(report.records[0].status, Excluded);
    assert!(report.records[0].left.is_some() && report.records[0].right.is_some());
}

#[test]
fn exclusions_do_not_apply_to_two_selected_files() {
    let dir = tempfile::tempdir().unwrap();
    let (l, r) = (dir.path().join("a.log"), dir.path().join("b.log"));
    fs::write(&l, b"same").unwrap();
    fs::write(&r, b"same").unwrap();
    let options = CompareOptions { exclusions: vec!["*.log".into()], ..CompareOptions::default() };
    let report = run_comparison(&l, &r, &options, &CancelToken::new(), &|_| {}).unwrap();
    assert_eq!(report.records[0].status, Identical);
}

#[test]
fn same_content_with_different_modification_times_is_identical_with_a_note() {
    let f = Fixture::new();
    let now = SystemTime::now();
    set_modified(&f.write(Side::Left, "far.txt", b"same"), now);
    set_modified(&f.write(Side::Right, "far.txt", b"same"), now - Duration::from_secs(3600));
    set_modified(&f.write(Side::Left, "near.txt", b"same"), now);
    set_modified(&f.write(Side::Right, "near.txt", b"same"), now - Duration::from_secs(1));

    let report = f.run();
    let far = record(&report, "far.txt");
    assert_eq!(far.status, Identical);
    assert_eq!(far.notes, vec![Note::ModifiedTimeDiffers]);
    // Within the FAT32 two-second tolerance.
    assert!(record(&report, "near.txt").notes.is_empty());
    assert_eq!(report.summary.identical_with_metadata_differences, 1);
}

#[test]
fn compares_two_individual_files() {
    let f = Fixture::new();
    let a = f.write(Side::Left, "a.txt", b"content");
    let b = f.write(Side::Right, "b.txt", b"content");
    let c = f.write(Side::Right, "c.txt", b"CONTENT");
    let run = |l: &Path, r: &Path| {
        let report = run_comparison(l, r, &CompareOptions::default(), &CancelToken::new(), &|_| {}).unwrap();
        assert_invariants(&report);
        report
    };

    let same = run(&a, &b);
    assert_eq!(same.comparison_type, ComparisonType::File);
    assert_eq!(by_path(&same), BTreeMap::from([("a.txt", (Identical, &Reason::ContentVerified))]));

    let different = run(&a, &c);
    assert_eq!(by_path(&different), BTreeMap::from([("a.txt", (Different, &Reason::ContentDiffers))]));
}

#[test]
fn rejects_invalid_selections() {
    let f = Fixture::new();
    let file = f.write(Side::Left, "a.txt", b"x");
    let folder = f.right.path();
    let missing = f.left.path().join("missing");
    let check = |l: &Path, r: &Path| validate_selection(l, r);

    assert_eq!(check(&file, folder), Err(SelectionError::KindMismatch));
    assert_eq!(check(folder, folder), Err(SelectionError::SamePath));
    assert_eq!(check(&missing, folder), Err(SelectionError::NotFound { side: Side::Left }));
    assert_eq!(check(folder, Path::new("relative/path")), Err(SelectionError::NotAbsolute { side: Side::Right }));
    assert_eq!(check(Path::new(""), folder), Err(SelectionError::Empty { side: Side::Left }));
    assert_eq!(check(f.left.path(), folder), Ok(ComparisonType::Folder));
}

#[test]
fn case_insensitive_policy_matches_names_differing_only_in_case() {
    let f = Fixture::new();
    f.write(Side::Left, "Photos/IMG.JPG", b"pixels");
    f.write(Side::Right, "photos/img.jpg", b"pixels");
    let options = CompareOptions { case_policy: CasePolicy::Insensitive, ..CompareOptions::default() };
    let report = f.run_with(&options, &CancelToken::new(), &|_| {});
    let photo = record(&report, "Photos/IMG.JPG");
    assert_eq!(photo.status, Identical);
    assert_eq!(photo.notes, vec![Note::NameCaseDiffers { right_name: "photos/img.jpg".into() }]);

    let sensitive = CompareOptions { case_policy: CasePolicy::Sensitive, ..CompareOptions::default() };
    let report = f.run_with(&sensitive, &CancelToken::new(), &|_| {});
    assert_eq!(report.summary.only_left, 1);
    assert_eq!(report.summary.only_right, 1);
    assert_eq!(report.summary.folders_only_left, 1);
    assert_eq!(report.summary.folders_only_right, 1);
}

#[test]
fn a_file_that_changes_after_scanning_is_never_verified() {
    let f = Fixture::new();
    let left_file = f.write(Side::Left, "growing.log", b"line 1\n");
    f.write(Side::Right, "growing.log", b"line 1\n");
    let (cancel, rules) = (CancelToken::new(), ExclusionRules::new(&[], CasePolicy::Sensitive));
    let left = scan_folder(f.left.path(), Side::Left, &rules, &cancel, &|_| {}).unwrap();
    let right = scan_folder(f.right.path(), Side::Right, &rules, &cancel, &|_| {}).unwrap();

    // Same length, different bytes, and a new timestamp: only the metadata check can catch it.
    fs::write(&left_file, b"line 2\n").unwrap();
    set_modified(&left_file, SystemTime::now() + Duration::from_secs(60));

    let output = compare_manifests(&left, &right, CasePolicy::Sensitive, 2, &cancel, &|_| {});
    assert_eq!(output.records.len(), 1);
    assert_eq!(output.records[0].status, UnableToCompare);
    assert_eq!(output.records[0].reason, Reason::ChangedDuringComparison { side: Side::Left });
}

#[test]
fn cancelling_before_start_produces_an_empty_cancelled_report() {
    let f = Fixture::new();
    f.both("a.txt", b"a");
    let cancel = CancelToken::new();
    cancel.cancel();
    let report = f.run_with(&CompareOptions::default(), &cancel, &|_| {});
    assert_eq!(report.outcome, Outcome::Cancelled);
    assert!(report.records.is_empty());
}

#[test]
fn cancelling_during_hashing_leaves_unchecked_files_unverified() {
    let f = Fixture::new();
    let big = vec![42u8; 2 * HASH_BUFFER_BYTES];
    for i in 0..6 {
        f.both(&format!("big{i}.bin"), &big);
    }
    f.write(Side::Left, "only.txt", b"x");

    let cancel = CancelToken::new();
    let options = CompareOptions { concurrency: 1, ..CompareOptions::default() };
    let on_progress = |p: Progress| {
        if let Progress::Comparing { bytes_done, .. } = p
            && bytes_done > 0
        {
            cancel.cancel();
        }
    };
    let report = f.run_with(&options, &cancel, &on_progress);

    assert_eq!(report.outcome, Outcome::Cancelled);
    assert_eq!(report.summary.identical, 0);
    assert_eq!(report.summary.unable_to_compare, 6);
    // Presence was established before hashing, so it is still reported.
    assert_eq!(report.summary.only_left, 1);
    assert!(report.summary.bytes_hashed < 12 * big.len() as u64);
}

#[test]
fn comparison_never_modifies_either_location() {
    let f = Fixture::new();
    let snapshot = |root: &Path| -> Vec<(PathBuf, Vec<u8>, SystemTime)> {
        let mut files = Vec::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(dir) = pending.pop() {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                let metadata = fs::metadata(&path).unwrap();
                if metadata.is_dir() {
                    pending.push(path);
                } else {
                    files.push((path.clone(), fs::read(&path).unwrap(), metadata.modified().unwrap()));
                }
            }
        }
        files.sort();
        files
    };
    f.both("a/b.txt", b"same");
    f.write(Side::Left, "c.txt", b"left");
    f.write(Side::Right, "c.txt", b"rite");
    let before = (snapshot(f.left.path()), snapshot(f.right.path()));
    f.run();
    assert_eq!(before, (snapshot(f.left.path()), snapshot(f.right.path())));
}

#[cfg(windows)]
#[test]
fn a_file_locked_by_another_program_is_unable_to_compare() {
    use std::os::windows::fs::OpenOptionsExt;
    let f = Fixture::new();
    let locked = f.write(Side::Left, "locked.db", b"data");
    f.write(Side::Right, "locked.db", b"data");
    // Share mode 0: no other handle may open the file while this one is alive.
    let _guard = File::options().read(true).share_mode(0).open(&locked).unwrap();

    let report = f.run();
    let r = record(&report, "locked.db");
    assert_eq!(r.status, UnableToCompare);
    assert!(
        matches!(r.reason, Reason::Io { side: Side::Left, problem: IoProblem::InUse, .. }),
        "unexpected reason {:?}",
        r.reason
    );
}

#[cfg(unix)]
#[test]
fn unreadable_files_and_folders_are_unable_to_compare() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    let secret = f.write(Side::Left, "secret.txt", b"data");
    f.write(Side::Right, "secret.txt", b"data");
    f.write(Side::Left, "private/inner.txt", b"x");
    f.write(Side::Right, "private/inner.txt", b"x");
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o000)).unwrap();
    let private = f.left.path().join("private");
    fs::set_permissions(&private, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&secret).is_ok() {
        eprintln!("skipping: running with privileges that ignore file permissions");
        fs::set_permissions(&private, fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }

    let report = f.run();
    fs::set_permissions(&private, fs::Permissions::from_mode(0o755)).unwrap();

    assert!(matches!(
        record(&report, "secret.txt").reason,
        Reason::Io { side: Side::Left, problem: IoProblem::PermissionDenied, .. }
    ));
    assert!(matches!(record(&report, "private").reason, Reason::FolderUnreadable { side: Side::Left, .. }));
    // The right side's file inside it cannot be called "only right": the left was never listed.
    assert!(matches!(record(&report, "private/inner.txt").reason, Reason::FolderUnreadable { side: Side::Left, .. }));
    assert_eq!(report.summary.folders_unreadable, 1);
    assert_eq!(report.summary.unable_to_compare, 2);
}

#[test]
fn symbolic_links_are_reported_and_never_followed() {
    let f = Fixture::new();
    f.both("target.txt", b"real");
    f.mkdir(Side::Left, "loop");
    let made = make_symlink(&f.left.path().join("target.txt"), &f.left.path().join("link.txt"), false)
        .and_then(|_| make_symlink(f.left.path(), &f.left.path().join("loop/back"), true))
        .and_then(|_| make_symlink(&f.right.path().join("target.txt"), &f.right.path().join("link.txt"), false));
    if let Err(error) = made {
        eprintln!("skipping: cannot create symbolic links here ({error})");
        return;
    }
    f.mkdir(Side::Right, "loop");

    let report = f.run();
    assert_eq!(by_path(&report).get("link.txt"), Some(&(Skipped, &Reason::Symlink)));
    // A link back to the root would loop forever if followed.
    assert_eq!(by_path(&report).get("loop/back"), Some(&(Skipped, &Reason::Symlink)));
    assert_eq!(report.summary.skipped, 2);
    assert_eq!(report.summary.identical, 1);
}

fn make_symlink(target: &Path, link: &Path, is_dir: bool) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        let _ = is_dir;
        std::os::unix::fs::symlink(target, link)
    }
    #[cfg(windows)]
    {
        // Needs Developer Mode or administrator rights; the test is skipped without them.
        if is_dir {
            std::os::windows::fs::symlink_dir(target, link)
        } else {
            std::os::windows::fs::symlink_file(target, link)
        }
    }
}

#[test]
fn reasons_serialise_in_the_shape_the_frontend_expects() {
    let reason = Reason::Io { side: Side::Left, problem: IoProblem::PermissionDenied, message: "denied".into() };
    assert_eq!(
        serde_json::to_value(&reason).unwrap(),
        serde_json::json!({ "kind": "io", "side": "left", "problem": "permissionDenied", "message": "denied" })
    );
    let note = Note::NameCaseDiffers { right_name: "a.txt".into() };
    assert_eq!(
        serde_json::to_value(&note).unwrap(),
        serde_json::json!({ "kind": "nameCaseDiffers", "rightName": "a.txt" })
    );
}

fn index_of(report: &ComparisonReport, path: &str) -> usize {
    report.records.iter().position(|r| r.relative_path == path).unwrap_or_else(|| panic!("no record for {path}"))
}

#[test]
fn inspects_differing_files_found_by_a_comparison() {
    let f = Fixture::new();
    f.write(Side::Left, "src/app.rs", b"fn main() {\n    run(1);\n}\n");
    f.write(Side::Right, "src/app.rs", b"fn main() {\n    run(2);\n}\n");
    f.write(Side::Left, "image.bin", b"\x89PNG\x00\x01\x02");
    f.write(Side::Right, "image.bin", b"\x89PNG\x00\x01\x03");
    f.both("same.txt", b"same");
    f.write(Side::Left, "only-left.txt", b"left");
    f.mkdir(Side::Left, "left-folder");
    f.write(Side::Left, "Case.txt", b"one\n");
    f.write(Side::Right, "case.txt", b"two\n");
    let options = CompareOptions { case_policy: CasePolicy::Insensitive, ..CompareOptions::default() };
    let report = f.run_with(&options, &CancelToken::new(), &|_| {});
    let cancel = CancelToken::new();

    let Inspection::Text { blocks, .. } = inspect(&report, index_of(&report, "src/app.rs"), &cancel).unwrap() else {
        panic!("expected a text diff");
    };
    let kinds: Vec<_> = blocks.iter().map(|b| b.kind).collect();
    assert_eq!(kinds, [BlockKind::Equal, BlockKind::Changed, BlockKind::Equal]);

    let binary = inspect(&report, index_of(&report, "image.bin"), &cancel).unwrap();
    assert_eq!(
        binary,
        Inspection::Binary {
            left: ContentKind::Binary,
            right: ContentKind::Binary,
            difference: ByteDifference::At { offset: 6 },
        }
    );

    // The right file is found under its own spelling.
    assert!(matches!(inspect(&report, index_of(&report, "Case.txt"), &cancel), Ok(Inspection::Text { .. })));

    for path in ["same.txt", "only-left.txt", "left-folder"] {
        let index = index_of(&report, path);
        assert!(!is_inspectable(&report.records[index]), "{path}");
        assert_eq!(inspect(&report, index, &cancel), Err(InspectError::NotInspectable), "{path}");
    }
    assert_eq!(inspect(&report, report.records.len(), &cancel), Err(InspectError::NotInspectable));
}

#[test]
fn inspection_refuses_to_show_a_file_edited_after_the_comparison() {
    let f = Fixture::new();
    f.write(Side::Left, "notes.txt", b"draft\n");
    let right = f.write(Side::Right, "notes.txt", b"final\n");
    let report = f.run();
    fs::write(&right, b"final, edited later\n").unwrap();
    let result = inspect(&report, index_of(&report, "notes.txt"), &CancelToken::new());
    assert_eq!(result, Err(InspectError::Changed { side: Side::Right }));
}

#[test]
fn inspection_never_modifies_either_file() {
    let f = Fixture::new();
    let left = f.write(Side::Left, "a.txt", b"one\r\ntwo\r\n");
    let right = f.write(Side::Right, "a.txt", b"one\ntwo\nthree\n");
    let report = f.run();
    let before = [fs::metadata(&left).unwrap(), fs::metadata(&right).unwrap()].map(|m| (m.len(), m.modified().ok()));
    inspect(&report, index_of(&report, "a.txt"), &CancelToken::new()).unwrap();
    let after = [fs::metadata(&left).unwrap(), fs::metadata(&right).unwrap()].map(|m| (m.len(), m.modified().ok()));
    assert_eq!(before, after);
    assert_eq!(fs::read(&left).unwrap(), b"one\r\ntwo\r\n");
}

// Edge cases from PRD §16 not covered above.

#[test]
fn deeply_nested_paths_beyond_the_old_windows_limit_are_compared() {
    // 40 levels of 12 characters: over 500 characters, past Windows' traditional 260.
    let f = Fixture::new();
    let deep: String = (0..40).map(|i| format!("level_{i:05}/")).collect();
    let path = format!("{deep}leaf.txt");
    f.both(&path, b"deep");
    f.write(Side::Left, &format!("{deep}changed.txt"), b"one");
    f.write(Side::Right, &format!("{deep}changed.txt"), b"two");
    assert!(f.left.path().join(&path).as_os_str().len() > 500);

    let report = f.run();
    assert_eq!(record(&report, &path).status, Identical);
    let changed = format!("{deep}changed.txt");
    assert_eq!(record(&report, &changed).status, Different);
    // Inspection reads the same long paths again.
    let inspection = inspect(&report, index_of(&report, &changed), &CancelToken::new());
    assert!(matches!(inspection, Ok(Inspection::Text { .. })), "{inspection:?}");
}

#[test]
fn a_file_deleted_after_scanning_is_unable_to_compare() {
    let f = Fixture::new();
    let doomed = f.write(Side::Left, "doomed.txt", b"same");
    f.write(Side::Right, "doomed.txt", b"same");
    let (cancel, rules) = (CancelToken::new(), ExclusionRules::new(&[], CasePolicy::Sensitive));
    let left = scan_folder(f.left.path(), Side::Left, &rules, &cancel, &|_| {}).unwrap();
    let right = scan_folder(f.right.path(), Side::Right, &rules, &cancel, &|_| {}).unwrap();
    fs::remove_file(&doomed).unwrap();

    let output = compare_manifests(&left, &right, CasePolicy::Sensitive, 1, &cancel, &|_| {});
    assert_eq!(output.records[0].status, UnableToCompare);
    assert!(
        matches!(output.records[0].reason, Reason::Io { side: Side::Left, problem: IoProblem::NotFound, .. }),
        "{:?}",
        output.records[0].reason
    );
}

#[test]
fn cancelling_during_scanning_reports_nothing_as_compared() {
    let f = Fixture::new();
    for i in 0..200 {
        f.both(&format!("d{}/f{i}.txt", i % 10), b"x");
    }
    let cancel = CancelToken::new();
    let on_progress = |p: Progress| {
        if let Progress::Scanning { entries_found, .. } = p
            && entries_found >= 50
        {
            cancel.cancel();
        }
    };
    let report = f.run_with(&CompareOptions::default(), &cancel, &on_progress);
    assert_eq!(report.outcome, Outcome::Cancelled);
    // A partial listing would make files look missing; nothing is reported instead.
    assert!(report.records.is_empty());
    assert_eq!(report.verdict().tone, VerdictTone::Different);
}

#[test]
fn broken_links_and_links_leaving_the_folder_are_skipped() {
    let f = Fixture::new();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("elsewhere.txt"), b"outside").unwrap();
    let made = make_symlink(&f.left.path().join("missing-target"), &f.left.path().join("broken"), false)
        .and_then(|_| make_symlink(outside.path(), &f.left.path().join("escape"), true));
    if let Err(error) = made {
        eprintln!("skipping: cannot create symbolic links here ({error})");
        return;
    }
    let report = f.run();
    assert_eq!(by_path(&report).get("broken"), Some(&(Skipped, &Reason::Symlink)));
    assert_eq!(by_path(&report).get("escape"), Some(&(Skipped, &Reason::Symlink)));
    // Nothing behind the link was listed.
    assert!(report.records.iter().all(|r| !r.relative_path.contains("elsewhere")));
}

#[cfg(unix)]
#[test]
fn special_entries_are_skipped_without_being_read() {
    let f = Fixture::new();
    let fifo = f.left.path().join("pipe");
    let status = std::process::Command::new("mkfifo").arg(&fifo).status();
    if !status.is_ok_and(|s| s.success()) {
        eprintln!("skipping: mkfifo is not available");
        return;
    }
    // Reading a FIFO with no writer would block forever; it must never be opened.
    let report = f.run();
    assert_eq!(by_path(&report).get("pipe"), Some(&(Skipped, &Reason::SpecialEntry)));
}

#[cfg(unix)]
#[test]
fn names_that_are_not_valid_unicode_are_still_compared() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let f = Fixture::new();
    let name = OsStr::from_bytes(b"caf\xe9.txt"); // Latin-1, not UTF-8.
    for side in [Side::Left, Side::Right] {
        if fs::write(f.root(side).join(name), b"same").is_err() {
            eprintln!("skipping: this filesystem only accepts UTF-8 names");
            return;
        }
    }
    let report = f.run();
    assert_eq!(report.records.len(), 1);
    assert_eq!(report.records[0].status, Identical);
    assert_eq!(report.records[0].relative_path, "caf\u{fffd}.txt");
}
