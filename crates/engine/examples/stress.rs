//! Large-folder stress run (PRD §17): builds two big folders with known differences, compares them,
//! and prints timings for each stage, cancellation and the work done on results afterwards.
//!
//! ```text
//! cargo run --release -p fileverge-engine --example stress -- <left-dir> <right-dir> [small-files] [large-mb]
//! ```
//!
//! The folders are created if they do not exist, and reused (not rebuilt) if they do. Defaults:
//! 100,000 small files and two 1,024 MB files per side. Peak memory is best read from outside, for
//! example with the operating system's process monitor. Delete the folders afterwards.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use fileverge_engine::*;

const FILES_PER_FOLDER: usize = 100;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(left), Some(right)) = (args.first(), args.get(1)) else {
        eprintln!("usage: stress <left-dir> <right-dir> [small-files] [large-mb]");
        std::process::exit(2);
    };
    let small: usize = args.get(2).map_or(100_000, |n| n.parse().expect("small-files is a number"));
    let large_mb: usize = args.get(3).map_or(1024, |n| n.parse().expect("large-mb is a number"));
    let (left, right) = (Path::new(left), Path::new(right));

    if left.exists() && right.exists() {
        println!("Reusing {} and {}", left.display(), right.display());
    } else {
        let started = Instant::now();
        build(left, right, small, large_mb);
        println!("Built fixture in {:.1} s", started.elapsed().as_secs_f64());
    }

    let options = CompareOptions { concurrency: 4, ..CompareOptions::default() };

    // Full run, timing each stage from the progress events.
    let started = Instant::now();
    let first_comparing = Mutex::new(None::<Duration>);
    let on_progress = |p: Progress| {
        if matches!(p, Progress::Comparing { .. }) {
            first_comparing.lock().unwrap().get_or_insert_with(|| started.elapsed());
        }
    };
    let report = run_comparison(left, right, &options, &CancelToken::new(), &on_progress).unwrap();
    let total = started.elapsed();
    let scan = first_comparing.into_inner().unwrap().unwrap_or(total);
    let s = &report.summary;
    println!("\nComparison: {:?}", report.outcome);
    println!("  records {}, files examined {}", report.records.len(), s.files_examined);
    println!(
        "  identical {}, different {}, only left {}, only right {}, unable {}",
        s.identical, s.different, s.only_left, s.only_right, s.unable_to_compare
    );
    println!("  verdict: {}", report.verdict().text);
    println!("  scan + pairing      {:>8.2} s", scan.as_secs_f64());
    println!("  verification        {:>8.2} s", (total - scan).as_secs_f64());
    println!("  total               {:>8.2} s", total.as_secs_f64());
    let mb = s.bytes_hashed as f64 / 1_048_576.0;
    println!("  hashed {mb:.0} MB at {:.0} MB/s", mb / (total - scan).as_secs_f64().max(0.001));

    // Cancellation responsiveness during scanning and during hashing.
    for (stage, when) in [("scanning", 0.3), ("hashing", 0.5)] {
        let cancel = CancelToken::new();
        let cancelled_at = Mutex::new(None::<Instant>);
        let on_progress = |p: Progress| {
            let due = match p {
                Progress::Scanning { entries_found, .. } => {
                    stage == "scanning" && f64::from(entries_found) > when * report.records.len() as f64
                }
                Progress::Comparing { bytes_done, bytes_total, .. } => {
                    stage == "hashing" && bytes_total > 0 && bytes_done as f64 > when * bytes_total as f64
                }
            };
            if due && !cancel.is_cancelled() {
                *cancelled_at.lock().unwrap() = Some(Instant::now());
                cancel.cancel();
            }
        };
        let cancelled = run_comparison(left, right, &options, &cancel, &on_progress).unwrap();
        let stopped_after = cancelled_at.into_inner().unwrap().map(|t| t.elapsed());
        println!(
            "Cancel during {stage}: outcome {:?}, returned {:.0} ms after cancelling",
            cancelled.outcome,
            stopped_after.map_or(f64::NAN, |d| d.as_secs_f64() * 1000.0)
        );
    }

    // Work done on the finished results.
    let time = |label: &str, work: &mut dyn FnMut() -> String| {
        let started = Instant::now();
        let detail = work();
        println!("  {label:<28} {:>8.0} ms  {detail}", started.elapsed().as_secs_f64() * 1000.0);
    };
    println!("\nResults:");
    for (label, sort, search) in [
        ("view: path order", SortKey::Path, ""),
        ("view: sort by name", SortKey::Name, ""),
        ("view: sort by size", SortKey::LeftSize, ""),
        ("view: search \"trip 7\"", SortKey::Path, "trip 7"),
    ] {
        let query =
            ResultQuery { statuses: Vec::new(), search: search.into(), sort, direction: SortDirection::Ascending };
        time(label, &mut || format!("{} rows", ResultView::new(&report.records, &query).indices.len()));
    }
    let context =
        ReportContext { time_zone: &chrono::Utc, generated_at_ms: 0, include_identical: true, generator: "stress" };
    time("CSV report", &mut || format!("{:.1} MB", csv_report(&report, &context).len() as f64 / 1_048_576.0));
    time("HTML report", &mut || format!("{:.1} MB", html_report(&report, &context).len() as f64 / 1_048_576.0));
    time("records as JSON (history)", &mut || {
        format!("{:.1} MB", serde_json::to_string(&report.records).unwrap().len() as f64 / 1_048_576.0)
    });
}

/// Small files spread over nested folders, two large files, and known differences on the right:
/// every 100th small file changed (same size), every 250th missing, 50 extra, the last large file
/// changed in its final byte (so both copies are read completely).
fn build(left: &Path, right: &Path, small: usize, large_mb: usize) {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for i in 0..small {
        let folder = format!("trip {}/day {}", i / (FILES_PER_FOLDER * 10), (i / FILES_PER_FOLDER) % 10);
        let name = format!("{folder}/photo_{i:06}.jpg");
        let len = 1024 + (next() % 7168) as usize;
        let mut data: Vec<u8> = (0..len).map(|_| next() as u8).collect();
        write(&left.join(&name), &data);
        if i % 250 == 0 {
            continue;
        }
        if i % 100 == 0 {
            *data.last_mut().unwrap() ^= 0xff;
        }
        write(&right.join(&name), &data);
    }
    for i in 0..50 {
        write(&right.join(format!("extra/new_{i}.txt")), b"only in the right folder");
    }
    let chunk: Vec<u8> = (0..1_048_576).map(|_| next() as u8).collect();
    for i in 0..2 {
        let name = format!("video/large_{i}.bin");
        for (side, root) in [(0, left), (1, right)] {
            let path = root.join(&name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let mut file = fs::File::create(&path).unwrap();
            for mb in 0..large_mb {
                if i == 1 && side == 1 && mb == large_mb - 1 {
                    let mut last = chunk.clone();
                    *last.last_mut().unwrap() ^= 0xff;
                    file.write_all(&last).unwrap();
                } else {
                    file.write_all(&chunk).unwrap();
                }
            }
        }
    }
}

fn write(path: &Path, data: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}
