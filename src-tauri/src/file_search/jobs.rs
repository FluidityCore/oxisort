//! The searches running right now, so the UI can cancel one by its id.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::error::CommandError;

#[derive(Default)]
pub struct FileSearches {
    running: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl FileSearches {
    /// Registers a search under `id` and returns its cancel flag.
    pub fn begin(&self, id: &str) -> Result<Arc<AtomicBool>, CommandError> {
        let mut running = self.lock();
        if running.contains_key(id) {
            return Err(CommandError::Unavailable(format!(
                "Search {id} is already running"
            )));
        }
        let flag = Arc::new(AtomicBool::new(false));
        running.insert(id.to_string(), Arc::clone(&flag));
        Ok(flag)
    }

    /// Asks the search `id` to stop. Does nothing if it already ended.
    pub fn cancel(&self, id: &str) {
        if let Some(flag) = self.lock().get(id) {
            flag.store(true, Ordering::SeqCst);
        }
    }

    pub fn finish(&self, id: &str) {
        self.lock().remove(id);
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Arc<AtomicBool>>> {
        self.running
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelling_sets_the_flag_of_that_search_only() {
        let searches = FileSearches::default();
        let first = searches.begin("a").expect("a");
        let second = searches.begin("b").expect("b");
        searches.cancel("a");
        assert!(first.load(Ordering::SeqCst));
        assert!(!second.load(Ordering::SeqCst));
    }

    #[test]
    fn an_id_is_free_again_once_its_search_finished() {
        let searches = FileSearches::default();
        searches.begin("a").expect("a");
        assert!(searches.begin("a").is_err());
        searches.finish("a");
        assert!(searches.begin("a").is_ok());
        searches.cancel("unknown");
    }
}
