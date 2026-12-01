//! Keeps comparisons in memory while the app runs. Persistence arrives with history (Phase 4).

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

    pub fn finish(&self, id: &str, report: ComparisonReport) {
        let mut entries = self.entries();
        // If the comparison was discarded while running, drop the report rather than resurrect it.
        if entries.contains_key(id) {
            entries.insert(id.to_owned(), Entry::Finished(Arc::new(Finished { report, view: Mutex::default() })));
        }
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
