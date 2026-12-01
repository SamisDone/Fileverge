//! Keeps the comparisons being shown in memory: the one running or just finished, and any opened
//! from history. History itself lives in the store.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use fileverge_engine::{CancelToken, ComparisonReport, ResultQuery, ResultView};

enum Entry {
    Running(CancelToken),
    Finished(Arc<Finished>),
}

/// A finished comparison and the most recent view of it. Scrolling fetches many pages of the same
/// view, so it is computed once per query rather than once per page.
pub struct Finished {
    pub report: ComparisonReport,
    view: Mutex<Option<(ResultQuery, Arc<ResultView>)>>,
}

impl Finished {
    pub fn view(&self, query: &ResultQuery) -> Arc<ResultView> {
        let mut cached = self.view.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((cached_query, view)) = cached.as_ref()
            && cached_query == query
        {
            return Arc::clone(view);
        }
        let view = Arc::new(ResultView::new(&self.report.records, query));
        *cached = Some((query.clone(), Arc::clone(&view)));
        view
    }
}

#[derive(Clone, Default)]
pub struct Comparisons(Arc<Mutex<HashMap<String, Entry>>>);

pub enum Lookup {
    Unknown,
    Running,
    Finished(Arc<Finished>),
}

impl Comparisons {
    fn entries(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        // A panic while holding this lock cannot leave the map half-updated (single insert/remove),
        // so recovering from poisoning is safe.
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn insert_running(&self, id: &str, cancel: CancelToken) {
        self.entries().insert(id.to_owned(), Entry::Running(cancel));
    }

    /// Returns the finished comparison, or `None` if it was discarded while running: its report is
    /// dropped rather than resurrected.
    pub fn finish(&self, id: &str, report: ComparisonReport) -> Option<Arc<Finished>> {
        let mut entries = self.entries();
        if !entries.contains_key(id) {
            return None;
        }
        let finished = Arc::new(Finished { report, view: Mutex::default() });
        entries.insert(id.to_owned(), Entry::Finished(Arc::clone(&finished)));
        Some(finished)
    }

    /// Makes a saved comparison available to queries, exports and inspection.
    pub fn insert_finished(&self, id: &str, report: ComparisonReport) -> Arc<Finished> {
        let finished = Arc::new(Finished { report, view: Mutex::default() });
        self.entries().insert(id.to_owned(), Entry::Finished(Arc::clone(&finished)));
        finished
    }

    /// Returns false if no comparison with this id is running.
    pub fn cancel(&self, id: &str) -> bool {
        match self.entries().get(id) {
            Some(Entry::Running(cancel)) => {
                cancel.cancel();
                true
            }
            _ => false,
        }
    }

    pub fn get(&self, id: &str) -> Lookup {
        match self.entries().get(id) {
            None => Lookup::Unknown,
            Some(Entry::Running(_)) => Lookup::Running,
            Some(Entry::Finished(report)) => Lookup::Finished(Arc::clone(report)),
        }
    }

    /// Forgets a comparison, cancelling it first if it is still running.
    pub fn discard(&self, id: &str) {
        if let Some(Entry::Running(cancel)) = self.entries().remove(id) {
            cancel.cancel();
        }
    }
}

/// The inspection currently reading files, if any. Only one result is shown at a time.
/// Each inspection carries the frontend's ticket, so a late cancel cannot stop a newer one.
#[derive(Default)]
pub struct CurrentInspection(Mutex<Option<(u32, CancelToken)>>);

impl CurrentInspection {
    /// Cancels the running inspection and returns the token for inspection `ticket`.
    pub fn replace(&self, ticket: u32) -> CancelToken {
        let token = CancelToken::new();
        if let Some((_, previous)) = self.lock().replace((ticket, token.clone())) {
            previous.cancel();
        }
        token
    }

    /// Cancels inspection `ticket` if it is still the current one.
    pub fn cancel(&self, ticket: u32) {
        let mut current = self.lock();
        if current.as_ref().is_some_and(|(t, _)| *t == ticket)
            && let Some((_, token)) = current.take()
        {
            token.cancel();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<(u32, CancelToken)>> {
        // Holds a single value, which a panic cannot leave half-written.
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
