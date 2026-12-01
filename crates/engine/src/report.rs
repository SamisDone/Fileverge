//! Shareable reports of a comparison (PRD FR-10): CSV for spreadsheets and scripts, HTML for people.
//! Both are built from the stored report alone, use the same sentences as the interface, and say
//! plainly when the comparison did not finish.

use std::fmt::{Display, Write};

use chrono::{DateTime, SecondsFormat, TimeZone};

use crate::compare::MODIFIED_TIME_TOLERANCE;
use crate::describe::{count, plural};
use crate::model::{
    CasePolicy, ComparisonReport, ComparisonStatus, ComparisonType, EntryInfo, EntryKind, Outcome, Preset, ResultRecord,
};

pub struct ReportContext<'a, Tz: TimeZone> {
    /// Every timestamp is shown in this time zone (in the app, the computer's own).
    pub time_zone: &'a Tz,
    /// When the report is being written, in milliseconds since the Unix epoch.
    pub generated_at_ms: i64,
    /// List identical files individually. Their number is always given.
    pub include_identical: bool,
    /// Product name and version, for the HTML footer.
    pub generator: &'a str,
}

const CSV_HEADER: [&str; 12] = [
    "Path",
    "Type",
    "Status",
    "Details",
    "Notes",
    "Left size (bytes)",
    "Right size (bytes)",
    "Left modified",
    "Right modified",
    "Left SHA-256",
    "Right SHA-256",
    "System message",
];

/// One row per result, in path order. UTF-8 with a byte order mark and CRLF line breaks, so
/// spreadsheet programs read non-English names correctly. Timestamps are RFC 3339 with the offset.
pub fn csv_report<Tz: TimeZone>(report: &ComparisonReport, context: &ReportContext<'_, Tz>) -> String {
    let mut out = String::from("\u{feff}");
    push_csv_row(&mut out, CSV_HEADER.iter().map(|h| (*h).to_owned()));
    for record in listed(report, context.include_identical) {
        let size = |e: &Option<EntryInfo>| e.as_ref().and_then(|e| e.size).map(|s| s.to_string()).unwrap_or_default();
        let time = |e: &Option<EntryInfo>| {
            modified(e, context.time_zone).map(|t| t.to_rfc3339_opts(SecondsFormat::Secs, true)).unwrap_or_default()
        };
        let hash = |e: &Option<EntryInfo>| e.as_ref().and_then(|e| e.sha256.clone()).unwrap_or_default();
        push_csv_row(
            &mut out,
            [
                spreadsheet_safe(&record.relative_path),
                kind_label(record).to_owned(),
                record.status.label().to_owned(),
                spreadsheet_safe(&record.reason.describe(record.status)),
                spreadsheet_safe(&notes(record).join("; ")),
                size(&record.left),
                size(&record.right),
                time(&record.left),
                time(&record.right),
                hash(&record.left),
                hash(&record.right),
                spreadsheet_safe(record.reason.system_message().unwrap_or_default()),
            ],
        );
    }
    out
}

fn listed(report: &ComparisonReport, include_identical: bool) -> impl Iterator<Item = &ResultRecord> {
    report.records.iter().filter(move |r| include_identical || r.status != ComparisonStatus::Identical)
}

fn push_csv_row(out: &mut String, fields: impl IntoIterator<Item = String>) {
    for (i, field) in fields.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        if field.contains([',', '"', '\n', '\r']) {
            out.push('"');
            out.push_str(&field.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(&field);
        }
    }
    out.push_str("\r\n");
}

/// Spreadsheet programs run text starting with these characters as a formula. A file named
/// `=HYPERLINK(...)` must stay text, so such values get a leading apostrophe (OWASP's advice).
fn spreadsheet_safe(text: &str) -> String {
    if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{text}") } else { text.to_owned() }
}

fn kind_label(record: &ResultRecord) -> &'static str {
    let label = |kind: EntryKind| match kind {
        EntryKind::File => "File",
        EntryKind::Directory => "Folder",
        EntryKind::Symlink => "Symbolic link",
        EntryKind::Other => "Special entry",
        EntryKind::Unknown => "Unknown",
    };
    match (record.left.as_ref().map(|e| e.kind), record.right.as_ref().map(|e| e.kind)) {
        (Some(EntryKind::File), Some(EntryKind::Directory)) => "File (left), folder (right)",
        (Some(EntryKind::Directory), Some(EntryKind::File)) => "Folder (left), file (right)",
        (Some(kind), _) | (None, Some(kind)) => label(kind),
        (None, None) => "",
    }
}

fn notes(record: &ResultRecord) -> Vec<String> {
    record.notes.iter().map(|n| n.describe()).collect()
}

fn modified<Tz: TimeZone>(entry: &Option<EntryInfo>, time_zone: &Tz) -> Option<DateTime<Tz>> {
    entry.as_ref().and_then(|e| e.modified_ms).and_then(|ms| time_zone.timestamp_millis_opt(ms).single())
}

/// A single self-contained page: no scripts, no external files, readable in any browser and in print.
pub fn html_report<Tz>(report: &ComparisonReport, context: &ReportContext<'_, Tz>) -> String
where
    Tz: TimeZone,
    Tz::Offset: Display,
{
    let tz = context.time_zone;
    let long_time = |ms: i64| match tz.timestamp_millis_opt(ms).single() {
        Some(t) => t.format("%-d %b %Y, %H:%M:%S").to_string(),
        None => "unknown time".to_owned(),
    };
    let backup = report.options.preset == Preset::Backup && report.comparison_type == ComparisonType::Folder;
    let title = report.title();
    let verdict = report.verdict();
    let s = &report.summary;
    let mut out = String::with_capacity(16 * 1024 + report.records.len() * 400);

    let _ = write!(
        out,
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{} — Fileverge report</title>\n<link rel=\"icon\" href=\"{}\">\n<style>{STYLE}</style>\n\
         </head>\n<body>\n<main>\n",
        html(&title),
        svg_data_uri(FAVICON)
    );
    let _ = write!(
        out,
        "<header>\n<p class=\"product\">{MARK}Fileverge comparison report</p>\n<h1>{}</h1>\n\
         <p class=\"meta\">Compared {} · {} · took {}</p>\n</header>\n",
        html(&title),
        long_time(report.started_at_ms),
        report.options.preset.label(),
        duration(report.duration_ms)
    );

    match &report.outcome {
        Outcome::Completed => {}
        Outcome::Cancelled => out.push_str(
            "<p class=\"incomplete\"><strong>Incomplete results.</strong> The comparison was cancelled before \
             it finished. Files that were not checked are listed under “Could not be compared”.</p>\n",
        ),
        Outcome::Failed { .. } => out.push_str(
            "<p class=\"incomplete\"><strong>Incomplete results.</strong> The comparison failed, so nothing \
             was verified.</p>\n",
        ),
    }
    let tone = format!("{:?}", verdict.tone).to_lowercase();
    let _ = writeln!(out, "<p class=\"verdict {tone}\">{}</p>", html(&verdict.text));

    // Locations
    let (left_label, right_label) = if backup { ("Left (original)", "Right (backup)") } else { ("Left", "Right") };
    let _ = write!(
        out,
        "<section>\n<h2>Locations</h2>\n<dl>\n<dt>{left_label}</dt><dd class=\"path\">{}</dd>\n\
         <dt>{right_label}</dt><dd class=\"path\">{}</dd>\n</dl>\n</section>\n",
        html(&report.left_root),
        html(&report.right_root)
    );

    // Summary
    out.push_str("<section>\n<h2>Summary</h2>\n<table class=\"stats\">\n<tbody>\n");
    let mut stat = |label: &str, value: String| {
        let _ = writeln!(out, "<tr><th scope=\"row\">{label}</th><td>{}</td></tr>", html(&value));
    };
    let completion = match &report.outcome {
        Outcome::Completed => "Completed".to_owned(),
        Outcome::Cancelled => "Cancelled — results are incomplete".to_owned(),
        Outcome::Failed { message } => format!("Failed — {message}"),
    };
    stat("Completion", completion);
    if report.comparison_type == ComparisonType::Folder {
        stat("Files examined", count(s.files_examined));
    }
    let identical = if s.identical_with_metadata_differences > 0 {
        format!(
            "{} ({} with a different modification time)",
            count(s.identical),
            count(s.identical_with_metadata_differences)
        )
    } else {
        count(s.identical)
    };
    stat("Identical", identical);
    stat("Different", count(s.different));
    stat(if backup { "Missing from the backup" } else { "Only on the left" }, count(s.only_left));
    stat(if backup { "Only in the backup" } else { "Only on the right" }, count(s.only_right));
    stat("Could not be compared", count(s.unable_to_compare));
    stat("Skipped", count(s.skipped));
    let folder_stats = [
        ("Folders only on the left", s.folders_only_left),
        ("Folders only on the right", s.folders_only_right),
        ("Folders that could not be listed", s.folders_unreadable),
        ("Excluded files", s.excluded_files),
        ("Excluded folders", s.excluded_folders),
    ];
    for (label, n) in folder_stats {
        if n > 0 {
            stat(label, count(n));
        }
    }
    stat("Data read for verification", bytes(s.bytes_hashed));
    stat("Duration", duration(report.duration_ms));
    out.push_str("</tbody>\n</table>\n</section>\n");

    // Settings
    let case = match report.options.case_policy {
        CasePolicy::Insensitive => "Ignored: names that differ only in letter case are the same file",
        CasePolicy::Sensitive => "Must match: names that differ only in letter case are different files",
    };
    // Already HTML: one element per rule, since a rule may itself contain spaces.
    let exclusions = if report.comparison_type == ComparisonType::File {
        "Not used when comparing two files".to_owned()
    } else if report.options.exclusions.is_empty() {
        "None — every file was included".to_owned()
    } else {
        report.options.exclusions.iter().map(|rule| format!("<code>{}</code>", html(rule))).collect()
    };
    let _ = write!(
        out,
        "<section>\n<h2>Settings</h2>\n<dl>\n<dt>Preset</dt><dd>{}</dd>\n<dt>Compared</dt><dd>{}</dd>\n\
         <dt>Letter case</dt><dd>{case}</dd>\n<dt>Exclusion rules</dt><dd>{exclusions}</dd>\n\
         <dt>Content</dt><dd>Files of the same size were read completely and compared by SHA-256. Files of \
         different sizes are different without being read.</dd>\n\
         <dt>Modification times</dt><dd>Differences over {} seconds are noted; they never decide whether \
         contents match.</dd>\n<dt>Symbolic links</dt><dd>Reported and not followed.</dd>\n</dl>\n</section>\n",
        report.options.preset.label(),
        if report.comparison_type == ComparisonType::File { "Two files" } else { "Two folders" },
        MODIFIED_TIME_TOLERANCE.as_secs()
    );

    // Results, problems first.
    use ComparisonStatus as S;
    let sections = [
        (S::UnableToCompare, "Could not be compared"),
        (S::Different, "Different"),
        (S::OnlyLeft, if backup { "Missing from the backup" } else { "Only on the left" }),
        (S::OnlyRight, if backup { "Only in the backup" } else { "Only on the right" }),
        (S::Skipped, "Skipped"),
        (S::Excluded, "Excluded"),
        (S::Identical, "Identical"),
    ];
    let short_time = |e: &Option<EntryInfo>| match modified(e, tz) {
        Some(t) => t.format("%Y-%m-%d %H:%M:%S").to_string(),
        None => "—".to_owned(),
    };
    for (status, heading) in sections {
        let records: Vec<&ResultRecord> = report.records.iter().filter(|r| r.status == status).collect();
        if records.is_empty() {
            continue;
        }
        let _ = write!(
            out,
            "<section>\n<h2 class=\"{}\">{heading} <span class=\"count\">{}</span></h2>\n",
            status_class(status),
            count(u32::try_from(records.len()).unwrap_or(u32::MAX))
        );
        if status == S::Identical && !context.include_identical {
            let _ = writeln!(
                out,
                "<p class=\"note\">{} not listed in this report.</p>\n</section>",
                plural(u32::try_from(records.len()).unwrap_or(u32::MAX), "identical file is", "identical files are")
            );
            continue;
        }
        let collapsed = status == S::Identical;
        if collapsed {
            out.push_str("<details>\n<summary>Show identical files</summary>\n");
        }
        out.push_str(
            "<table class=\"results\">\n<thead><tr><th>Path</th><th>Details</th><th class=\"num\">Left size</th>\
             <th class=\"num\">Right size</th><th>Left modified</th><th>Right modified</th></tr></thead>\n<tbody>\n",
        );
        for record in records {
            let folder = if record.is_directory() { "/" } else { "" };
            let _ = write!(out, "<tr><td class=\"path\">{}{folder}", html(&record.relative_path));
            let (left_hash, right_hash) = (sha256(&record.left), sha256(&record.right));
            match (left_hash, right_hash) {
                (Some(l), Some(r)) if l == r => {
                    let _ = write!(out, "<span class=\"hash\">SHA-256 {l}</span>");
                }
                (l, r) => {
                    for (side, h) in [("Left", l), ("Right", r)] {
                        if let Some(h) = h {
                            let _ = write!(out, "<span class=\"hash\">{side} SHA-256 {h}</span>");
                        }
                    }
                }
            }
            let _ = write!(out, "</td><td>{}", html(&record.reason.describe(record.status)));
            for note in notes(record) {
                let _ = write!(out, "<span class=\"detail\">{}</span>", html(&note));
            }
            if let Some(message) = record.reason.system_message() {
                let _ = write!(out, "<span class=\"detail\">System message: {}</span>", html(message));
            }
            let size = |e: &Option<EntryInfo>| match e.as_ref().and_then(|e| e.size) {
                Some(n) => format!("<td class=\"num\" title=\"{} bytes\">{}</td>", count(n), bytes(n)),
                None => "<td class=\"num\">—</td>".to_owned(),
            };
            let _ = writeln!(
                out,
                "</td>{}{}<td class=\"time\">{}</td><td class=\"time\">{}</td></tr>",
                size(&record.left),
                size(&record.right),
                short_time(&record.left),
                short_time(&record.right)
            );
        }
        out.push_str("</tbody>\n</table>\n");
        if collapsed {
            out.push_str("</details>\n");
        }
        out.push_str("</section>\n");
    }

    let generated = tz.timestamp_millis_opt(context.generated_at_ms).single();
    let offset = generated.as_ref().map(|t| t.format("UTC%:z").to_string()).unwrap_or_else(|| "UTC".into());
    let _ = write!(
        out,
        "<footer>\n<p>Written by {} on {}. Times are in the time zone of the computer that wrote this report \
         ({offset}).</p>\n<p>These results describe the files as they were when they were compared; they may \
         have changed since. Fileverge only reads the locations it compares and never changes them.</p>\n\
         </footer>\n</main>\n</body>\n</html>\n",
        html(context.generator),
        long_time(context.generated_at_ms)
    );
    out
}

/// The logo mark, coloured by the page's stylesheet, and the favicon. Both are generated by
/// branding/build.py.
const MARK: &str = include_str!("brand/mark.svg");
const FAVICON: &str = include_str!("brand/favicon.svg");

/// An SVG as a `data:` URL without base64: only the characters URLs and attributes care about
/// are escaped.
fn svg_data_uri(svg: &str) -> String {
    let encoded = svg.replace('%', "%25").replace('#', "%23").replace('"', "'").replace('<', "%3C").replace('>', "%3E");
    format!("data:image/svg+xml,{encoded}")
}

fn sha256(entry: &Option<EntryInfo>) -> Option<&str> {
    entry.as_ref().and_then(|e| e.sha256.as_deref())
}

fn status_class(status: ComparisonStatus) -> &'static str {
    match status {
        ComparisonStatus::Identical => "identical",
        ComparisonStatus::Different => "different",
        ComparisonStatus::OnlyLeft | ComparisonStatus::OnlyRight => "one-side",
        ComparisonStatus::UnableToCompare => "unable",
        ComparisonStatus::Skipped | ComparisonStatus::Excluded => "neutral",
    }
}

fn html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Binary multiples with conventional labels, as in the interface: 1536 → "1.5 KB".
fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["bytes", "KB", "MB", "GB", "TB"];
    if n < 1024 {
        return format!("{} {}", count(n), if n == 1 { "byte" } else { "bytes" });
    }
    #[allow(clippy::cast_precision_loss)] // Display only.
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value < 10.0 { format!("{value:.1} {}", UNITS[unit]) } else { format!("{value:.0} {}", UNITS[unit]) }
}

fn duration(ms: u64) -> String {
    if ms < 1000 {
        return format!("{ms} ms");
    }
    let seconds = ms / 1000;
    if seconds < 60 {
        return format!("{}.{} s", seconds, (ms % 1000) / 100);
    }
    format!("{} min {} s", seconds / 60, seconds % 60)
}

/// Light and dark palettes match the app. Printing uses the light one.
const STYLE: &str = r#"
:root{color-scheme:light dark;--bg:#f4f5f6;--panel:#fff;--line:#d9dce0;--text:#1b1f24;--muted:#59616b;--brand:#1e6b5a;
--identical:#237a46;--different:#94600b;--one-side:#2a62a8;--unable:#b42a2a;--neutral:#68707a;--warn-bg:#fbf1dc}
@media (prefers-color-scheme:dark){:root{--bg:#15181c;--panel:#1c2025;--line:#2c3239;--text:#e4e7eb;--brand:#5cbf9f;
--muted:#9aa3ad;--identical:#5cbf85;--different:#e0a645;--one-side:#6ea6e8;--unable:#ec7a7a;--neutral:#959ea8;
--warn-bg:#2c2619}}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--text);font:14px/1.5 "Segoe UI",system-ui,Ubuntu,"Noto Sans",sans-serif}
main{max-width:1200px;margin:0 auto;padding:32px 24px 48px}
h1{font-size:22px;margin:2px 0 4px}
h2{font-size:15px;margin:0 0 8px}
.product,.meta,.note,footer{color:var(--muted)}
.product{margin:0;font-size:13px;display:flex;align-items:center;gap:6px;--mark-left:var(--text);--mark-right:var(--brand)}
.product svg{width:16px;height:16px;flex:none}
.meta{margin:0}
section{margin-top:28px}
.verdict{font-size:16px;font-weight:600;margin:20px 0 0}
.incomplete{margin:20px 0 0;padding:10px 12px;background:var(--warn-bg);border-left:3px solid var(--different)}
.identical{color:var(--identical)}.different{color:var(--different)}.one-side{color:var(--one-side)}
.unable{color:var(--unable)}.neutral{color:var(--neutral)}
.count{font-weight:400;color:var(--muted)}
dl{display:grid;grid-template-columns:max-content minmax(0,1fr);gap:4px 16px;margin:0}
dt{color:var(--muted)}dd{margin:0}
code{margin-right:10px}
.path,.hash,code{font-family:"Cascadia Mono",Consolas,"DejaVu Sans Mono",monospace;font-size:12.5px;overflow-wrap:anywhere}
.hash,.detail{display:block;color:var(--muted)}
.hash{font-size:11.5px}
table{border-collapse:collapse;width:100%;background:var(--panel)}
th,td{text-align:left;vertical-align:top;padding:5px 10px;border-bottom:1px solid var(--line)}
thead th{font-weight:600;color:var(--muted);white-space:nowrap}
.stats{width:auto;min-width:360px}.stats th{font-weight:400;color:var(--muted)}
.num{text-align:right;font-variant-numeric:tabular-nums;white-space:nowrap}
.time{white-space:nowrap;font-variant-numeric:tabular-nums;color:var(--muted)}
td{font-variant-numeric:tabular-nums}
summary{cursor:pointer;margin-bottom:8px}
footer{margin-top:40px;font-size:13px}footer p{margin:4px 0}
@media print{:root{color-scheme:light}body{background:#fff}main{max-width:none;padding:0}details>summary{display:none}}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CompareOptions, Note, Reason, Side, Summary};
    use chrono::{FixedOffset, Utc};

    fn file(size: u64, sha256: Option<&str>) -> Option<EntryInfo> {
        Some(EntryInfo {
            kind: EntryKind::File,
            size: Some(size),
            // 2026-12-01 07:48:28 UTC
            modified_ms: Some(1_796_111_308_000),
            sha256: sha256.map(str::to_owned),
        })
    }

    fn record(path: &str, status: ComparisonStatus, reason: Reason) -> ResultRecord {
        ResultRecord {
            relative_path: path.into(),
            status,
            reason,
            notes: Vec::new(),
            left: file(10, None),
            right: file(10, None),
        }
    }

    fn sample(outcome: Outcome) -> ComparisonReport {
        let mut same = record("docs/same.txt", ComparisonStatus::Identical, Reason::ContentVerified);
        same.left = file(10, Some("ab12"));
        same.right = file(10, Some("ab12"));
        same.notes.push(Note::ModifiedTimeDiffers);
        let mut missing = record("=cmd|calc.txt", ComparisonStatus::OnlyLeft, Reason::Missing);
        missing.right = None;
        let records = vec![
            same,
            missing,
            record(
                "locked, \"quoted\".db",
                ComparisonStatus::UnableToCompare,
                Reason::Io { side: Side::Left, problem: crate::model::IoProblem::Other, message: "<boom>".into() },
            ),
            ResultRecord {
                left: Some(EntryInfo { kind: EntryKind::Directory, size: None, modified_ms: None, sha256: None }),
                right: None,
                ..record("node_modules", ComparisonStatus::Excluded, Reason::Excluded { rule: "node_modules/".into() })
            },
        ];
        ComparisonReport {
            comparison_type: ComparisonType::Folder,
            left_root: "C:\\data\\Photos".into(),
            right_root: "E:\\Backup <2026>".into(),
            options: CompareOptions {
                preset: Preset::Backup,
                exclusions: vec!["node_modules/".into()],
                ..CompareOptions::default()
            },
            started_at_ms: 1_796_111_308_000,
            outcome,
            summary: Summary::from_records(&records, 20),
            duration_ms: 2345,
            records,
        }
    }

    fn context(include_identical: bool) -> ReportContext<'static, Utc> {
        ReportContext {
            time_zone: &Utc,
            generated_at_ms: 1_796_111_400_000,
            include_identical,
            generator: "Fileverge 0.1.0",
        }
    }

    #[test]
    fn csv_lists_every_result_with_escaping_and_formula_protection() {
        let csv = csv_report(&sample(Outcome::Completed), &context(true));
        assert!(csv.starts_with('\u{feff}'));
        let lines: Vec<&str> = csv.trim_start_matches('\u{feff}').split("\r\n").collect();
        assert_eq!(lines[0], CSV_HEADER.join(","));
        assert_eq!(
            lines[1],
            "docs/same.txt,File,Identical,Same content (SHA-256 verified),Modification times differ,10,10,\
             2026-12-01T07:48:28Z,2026-12-01T07:48:28Z,ab12,ab12,"
        );
        assert!(lines[2].starts_with("'=cmd|calc.txt,File,Only left,Not in the right location,,10,,"));
        assert!(lines[3].starts_with("\"locked, \"\"quoted\"\".db\",File,Unable to compare,"));
        assert!(lines[3].ends_with(",<boom>"));
        assert!(lines[4].starts_with("node_modules,Folder,Excluded,Excluded by the rule “node_modules/”"));
        assert_eq!(lines.len(), 6); // Four rows, header, and the empty string after the final CRLF.
    }

    #[test]
    fn csv_can_leave_out_identical_files() {
        let csv = csv_report(&sample(Outcome::Completed), &context(false));
        assert!(!csv.contains("docs/same.txt"));
        assert!(csv.contains("calc.txt"));
    }

    #[test]
    fn csv_times_carry_the_time_zone_offset() {
        let dhaka = FixedOffset::east_opt(6 * 3600).unwrap();
        let context = ReportContext {
            time_zone: &dhaka,
            generated_at_ms: 0,
            include_identical: true,
            generator: "Fileverge 0.1.0",
        };
        assert!(csv_report(&sample(Outcome::Completed), &context).contains("2026-12-01T13:48:28+06:00"));
    }

    #[test]
    fn html_is_escaped_and_states_settings_and_counts() {
        let page = html_report(&sample(Outcome::Completed), &context(true));
        assert!(page.contains("<title>Photos and Backup &lt;2026&gt; — Fileverge report</title>"));
        assert!(page.contains("System message: &lt;boom&gt;"));
        assert!(!page.contains("<boom>"));
        assert!(page.contains("Backup verification"));
        assert!(page.contains("<dt>Exclusion rules</dt><dd><code>node_modules/</code></dd>"));
        assert!(page.contains("Missing from the backup <span class=\"count\">1</span>"));
        assert!(page.contains("Excluded <span class=\"count\">1</span>"));
        assert!(page.contains("<td class=\"path\">node_modules/"));
        assert!(page.contains("SHA-256 ab12"));
        assert!(page.contains("Compared 1 Dec 2026, 07:48:28 · Backup verification · took 2.3 s"));
        assert!(!page.contains("Incomplete results"));
        assert!(!page.contains("<script"));
        assert!(page.contains("<link rel=\"icon\" href=\"data:image/svg+xml,%3Csvg"));
        assert!(page.contains("style=\"fill:var(--mark-left)\""));
    }

    #[test]
    fn html_marks_incomplete_runs() {
        let page = html_report(&sample(Outcome::Cancelled), &context(true));
        assert!(page.contains("<strong>Incomplete results.</strong> The comparison was cancelled"));
        assert!(page.contains("Cancelled — results are incomplete"));
        let failed = html_report(&sample(Outcome::Failed { message: "gone".into() }), &context(true));
        assert!(failed.contains("Failed — gone"));
    }

    #[test]
    fn html_can_leave_out_identical_files_but_still_counts_them() {
        let page = html_report(&sample(Outcome::Completed), &context(false));
        assert!(page.contains("1 identical file is not listed in this report."));
        assert!(!page.contains("docs/same.txt"));
    }

    #[test]
    fn sizes_and_durations_read_naturally() {
        assert_eq!(bytes(1), "1 byte");
        assert_eq!(bytes(1536), "1.5 KB");
        assert_eq!(bytes(50 * 1024 * 1024), "50 MB");
        assert_eq!(duration(450), "450 ms");
        assert_eq!(duration(2345), "2.3 s");
        assert_eq!(duration(125_000), "2 min 5 s");
    }
}
