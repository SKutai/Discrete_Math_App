//! Progress (lessons visited, puzzles solved, practice answered correctly),
//! kept in localStorage under one versioned key.
//!
//! Keys: `visited:<section>`, `puzzle:<section>/<puzzle id>`,
//! `practice:<section>/<generator id>`. The stored value is the keys joined
//! by newlines. Missing or unavailable storage degrades to in-memory progress.

use std::collections::BTreeSet;

use leptos::prelude::*;

/// The localStorage key (bump the version if the format changes).
pub const STORAGE_KEY: &str = "dm-lab.progress.v1";

/// A `Copy` handle to the reactive progress set. The shell provides it with
/// `provide_context(Progress::load())`; widgets use `Progress::get()`.
#[derive(Clone, Copy)]
pub struct Progress(RwSignal<BTreeSet<String>>);

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

impl Progress {
    pub fn load() -> Self {
        let set = storage()
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
            .map(|raw| {
                raw.lines()
                    .filter(|l| !l.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        Progress(RwSignal::new(set))
    }

    /// The progress from context, if the shell provided one.
    pub fn get() -> Option<Self> {
        use_context::<Progress>()
    }

    /// Reactive membership test.
    pub fn has(&self, key: &str) -> bool {
        self.0.with(|s| s.contains(key))
    }

    /// Reactive count of keys starting with `prefix`.
    pub fn count(&self, prefix: &str) -> usize {
        self.0
            .with(|s| s.iter().filter(|k| k.starts_with(prefix)).count())
    }

    /// Records a key (no-op if already present) and writes through.
    pub fn mark(&self, key: String) {
        if self.0.with_untracked(|s| s.contains(&key)) {
            return;
        }
        self.0.update(|s| {
            s.insert(key);
        });
        let joined = self
            .0
            .with_untracked(|s| s.iter().cloned().collect::<Vec<_>>().join("\n"));
        if let Some(st) = storage() {
            let _ = st.set_item(STORAGE_KEY, &joined);
        }
    }

    pub fn visited_key(section: &str) -> String {
        format!("visited:{section}")
    }
    pub fn puzzle_key(section: &str, id: &str) -> String {
        format!("puzzle:{section}/{id}")
    }
    pub fn practice_key(section: &str, id: &str) -> String {
        format!("practice:{section}/{id}")
    }
}
