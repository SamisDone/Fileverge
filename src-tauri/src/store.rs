//! Local storage for settings and comparison history (PRD §12.5), in one SQLite file in the app's
//! data folder. Only what Fileverge produced is stored: paths, settings, summaries and result
//! records. File contents are never stored.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use fileverge_engine::ComparisonReport;
use rusqlite::{Connection, OptionalExtension, params};

use crate::settings::Settings;

const SCHEMA_VERSION: i64 = 1;

/// Cheap to clone; every clone uses the same connection. If the database could not be opened, the
/// app still works, and every storage call reports why.
#[derive(Clone)]
pub struct Store(Arc<Mutex<Result<Connection, String>>>);

/// A comparison in history, without its result records.
#[derive(Debug)]
pub struct Saved {
    pub id: String,
    pub report: ComparisonReport,
    pub record_count: u32,
}

impl Store {
    pub fn open(path: &Path) -> Self {
        let connection = (|| {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            let connection = Connection::open(path).map_err(|e| e.to_string())?;
            // A second Fileverge window may be saving at the same moment; wait for it rather than fail.
            connection.busy_timeout(Duration::from_secs(10)).map_err(|e| e.to_string())?;
            migrate(&connection).map_err(|e| e.to_string())?;
            Ok(connection)
        })();
        Self(Arc::new(Mutex::new(connection.map_err(|e: String| format!("{e} ({})", path.display())))))
    }

    pub fn unavailable(message: String) -> Self {
        Self(Arc::new(Mutex::new(Err(message))))
    }

    fn with<T>(&self, work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>) -> Result<T, String> {
        // A panic inside `work` cannot leave the connection half-updated: writes run in transactions.
        let mut guard: MutexGuard<'_, _> = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        match guard.as_mut() {
            Ok(connection) => work(connection).map_err(|e| e.to_string()),
            Err(message) => Err(format!("The history database could not be opened: {message}")),
        }
    }

    /// `Ok(None)` when nothing has been saved yet.
    pub fn settings(&self) -> Result<Option<Settings>, String> {
        let json: Option<String> =
            self.with(|c| c.query_row("SELECT json FROM settings WHERE id = 1", [], |row| row.get(0)).optional())?;
        json.map(|json| serde_json::from_str(&json).map_err(|e| format!("Saved settings could not be read: {e}")))
            .transpose()
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        self.with(|c| {
            c.execute(
                "INSERT INTO settings (id, json) VALUES (1, ?1) ON CONFLICT (id) DO UPDATE SET json = excluded.json",
                params![json],
            )
            .map(drop)
        })
    }

    /// Saves a comparison and its records, then keeps only the newest `keep` comparisons.
    pub fn save_comparison(&self, id: &str, report: &ComparisonReport, keep: u32) -> Result<(), String> {
        let header = serde_json::to_string(&header_of(report)).map_err(|e| e.to_string())?;
        let records = serde_json::to_string(&report.records).map_err(|e| e.to_string())?;
        let record_count = i64::try_from(report.records.len()).unwrap_or(i64::MAX);
        self.with(|c| {
            let tx = c.transaction()?;
            tx.execute(
                "INSERT OR REPLACE INTO comparisons (id, started_at, record_count, report, records)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, report.started_at_ms, record_count, header, records],
            )?;
            tx.execute(
                "DELETE FROM comparisons WHERE id NOT IN
                   (SELECT id FROM comparisons ORDER BY started_at DESC LIMIT ?1)",
                params![keep],
            )?;
            tx.commit()
        })
    }

    /// Newest first. Entries that can no longer be read (from a future version, say) are left out.
    pub fn history(&self) -> Result<Vec<Saved>, String> {
        let rows: Vec<(String, String, i64)> = self.with(|c| {
            let mut statement =
                c.prepare("SELECT id, report, record_count FROM comparisons ORDER BY started_at DESC")?;
            statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?.collect()
        })?;
        Ok(rows
            .into_iter()
            .filter_map(|(id, header, record_count)| {
                let report = serde_json::from_str(&header).ok()?;
                Some(Saved { id, report, record_count: u32::try_from(record_count).unwrap_or(u32::MAX) })
            })
            .collect())
    }

    /// The full report, records included. `Ok(None)` if there is no such comparison.
    pub fn load(&self, id: &str) -> Result<Option<ComparisonReport>, String> {
        let row: Option<(String, String)> = self.with(|c| {
            c.query_row("SELECT report, records FROM comparisons WHERE id = ?1", params![id], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()
        })?;
        let Some((header, records)) = row else { return Ok(None) };
        let unreadable = |e: serde_json::Error| format!("This saved comparison could not be read: {e}");
        let mut report: ComparisonReport = serde_json::from_str(&header).map_err(unreadable)?;
        report.records = serde_json::from_str(&records).map_err(unreadable)?;
        Ok(Some(report))
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        self.with(|c| c.execute("DELETE FROM comparisons WHERE id = ?1", params![id]).map(drop))
    }

    pub fn clear(&self) -> Result<(), String> {
        self.with(|c| c.execute("DELETE FROM comparisons", []).map(drop))
    }

    /// Size of the database on disk, in bytes.
    pub fn size(&self) -> Result<u64, String> {
        self.with(|c| {
            c.query_row("SELECT page_count * page_size FROM pragma_page_count(), pragma_page_size()", [], |row| {
                row.get::<_, i64>(0)
            })
        })
        .map(|bytes| u64::try_from(bytes).unwrap_or(0))
    }
}

fn migrate(connection: &Connection) -> rusqlite::Result<()> {
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version >= SCHEMA_VERSION {
        return Ok(());
    }
    // `auto_vacuum` must be chosen before the first table exists; with FULL, deleted history
    // gives its space back to the disk.
    connection.execute_batch(
        "PRAGMA auto_vacuum = FULL;
         BEGIN;
         CREATE TABLE IF NOT EXISTS settings (
           id INTEGER PRIMARY KEY CHECK (id = 1),
           json TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS comparisons (
           id TEXT PRIMARY KEY,
           started_at INTEGER NOT NULL,
           record_count INTEGER NOT NULL,
           report TEXT NOT NULL,
           records TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS comparisons_by_start ON comparisons (started_at);
         PRAGMA user_version = 1;
         COMMIT;",
    )
}

/// The report without its records, which are stored separately so history lists stay quick.
fn header_of(report: &ComparisonReport) -> ComparisonReport {
    ComparisonReport {
        comparison_type: report.comparison_type,
        left_root: report.left_root.clone(),
        right_root: report.right_root.clone(),
        options: report.options.clone(),
        started_at_ms: report.started_at_ms,
        outcome: report.outcome.clone(),
        summary: report.summary.clone(),
        duration_ms: report.duration_ms,
        records: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fileverge_engine::{CompareOptions, ComparisonType, Outcome, Summary};

    fn report(started_at_ms: i64, records: usize) -> ComparisonReport {
        use fileverge_engine::{ComparisonStatus, Reason, ResultRecord};
        let records: Vec<ResultRecord> = (0..records)
            .map(|i| ResultRecord {
                relative_path: format!("f{i}"),
                status: ComparisonStatus::OnlyLeft,
                reason: Reason::Missing,
                notes: Vec::new(),
                left: None,
                right: None,
            })
            .collect();
        ComparisonReport {
            comparison_type: ComparisonType::Folder,
            left_root: "L".into(),
            right_root: "R".into(),
            options: CompareOptions::default(),
            started_at_ms,
            outcome: Outcome::Completed,
            summary: Summary::from_records(&records, 0),
            duration_ms: 1,
            records,
        }
    }

    fn store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("nested").join("history.sqlite3"));
        (dir, store)
    }

    #[test]
    fn settings_round_trip() {
        let (_dir, store) = store();
        assert_eq!(store.settings().unwrap(), None);
        let settings = Settings { history_limit: 50, ..Settings::default() };
        store.save_settings(&settings).unwrap();
        store.save_settings(&settings).unwrap();
        assert_eq!(store.settings().unwrap(), Some(settings));
    }

    #[test]
    fn history_keeps_the_newest_comparisons_with_their_records() {
        let (_dir, store) = store();
        for (id, started) in [("a", 1), ("b", 3), ("c", 2)] {
            store.save_comparison(id, &report(started, 3), 2).unwrap();
        }
        let ids: Vec<String> = store.history().unwrap().into_iter().map(|s| s.id).collect();
        assert_eq!(ids, vec!["b", "c"]);
        let saved = &store.history().unwrap()[0];
        assert_eq!(saved.record_count, 3);
        assert!(saved.report.records.is_empty(), "lists do not load records");
        assert_eq!(store.load("b").unwrap(), Some(report(3, 3)));
        assert_eq!(store.load("a").unwrap(), None);

        store.delete("b").unwrap();
        assert_eq!(store.history().unwrap().len(), 1);
        store.clear().unwrap();
        assert!(store.history().unwrap().is_empty());
        assert!(store.size().unwrap() > 0);
    }

    #[test]
    fn reopening_keeps_what_was_saved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.sqlite3");
        Store::open(&path).save_comparison("x", &report(1, 1), 10).unwrap();
        assert_eq!(Store::open(&path).history().unwrap().len(), 1);
    }

    #[test]
    fn an_unavailable_store_explains_itself() {
        let store = Store::unavailable("disk full".into());
        assert!(store.history().unwrap_err().contains("disk full"));
    }
}
