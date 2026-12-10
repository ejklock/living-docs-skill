//! The task that watches one bundle and reports what its scans find.
//!
//! One task per bundle with a listener. Two things wake it: a server write
//! ([`super::Events::wrote`]) and a file watcher on the bundle, both coalesced
//! over [`WINDOW`]. Each wake rescans and reports only the difference from the
//! last scan, so a change seen by both is reported once. While the bundle does
//! not exist there is nothing to watch, so the task asks again every
//! [`RECHECK`] until it holds a watcher.

use super::{depart, locked, Changes, Shared, Wake};
use crate::records;
use notify_debouncer_mini::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{new_debouncer, DebounceEventResult, Debouncer};
use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;

/// How long a burst of changes is gathered before one scan.
const WINDOW: Duration = Duration::from_millis(200);

/// How often a task without a watcher asks again whether the bundle exists,
/// so a bundle created after the listen is seen without a wake to trigger it.
const RECHECK: Duration = Duration::from_secs(1);

/// Each record in force by URI, with a hash of its file.
type Seen = BTreeMap<String, u64>;

fn scan(docs_dir: &Path) -> Seen {
    records::entries(docs_dir)
        .into_iter()
        .map(|entry| {
            let mut hasher = DefaultHasher::new();
            entry.contents.hash(&mut hasher);
            (entry.uri, hasher.finish())
        })
        .collect()
}

/// What differs between two scans: whether the set of records changed, and
/// the URIs whose file changed.
pub(super) fn changes(before: &Seen, after: &Seen) -> Changes {
    let updated = after
        .iter()
        .filter(|(uri, hash)| before.get(*uri).is_some_and(|old| old != *hash))
        .map(|(uri, _)| uri.clone())
        .collect();
    Changes {
        list: before.keys().ne(after.keys()),
        updated,
    }
}

/// Builds the watcher before the first scan, so an edit between the two is
/// still reported.
pub(super) fn start(
    shared: Arc<Mutex<Shared>>,
    docs_dir: PathBuf,
    wake: UnboundedSender<Wake>,
    woken: tokio::sync::mpsc::UnboundedReceiver<Wake>,
) -> JoinHandle<()> {
    let watcher = watcher(&docs_dir, &wake);
    let first_scan = scan(&docs_dir);
    tokio::spawn(
        Watch {
            docs_dir,
            shared,
            seen: first_scan,
            watcher,
            wake,
        }
        .run(woken),
    )
}

/// A watcher on the bundle whose every result, an error included, wakes the
/// task; `None` while the bundle does not exist or the watcher cannot start,
/// when only server writes are seen.
fn watcher(docs_dir: &Path, wake: &UnboundedSender<Wake>) -> Option<Debouncer<RecommendedWatcher>> {
    if !docs_dir.is_dir() {
        return None;
    }
    let wake = wake.clone();
    let on_result = move |_: DebounceEventResult| {
        let _ = wake.send(Wake::Watched);
    };
    let mut debouncer = new_debouncer(WINDOW, on_result).ok()?;
    debouncer
        .watcher()
        .watch(docs_dir, RecursiveMode::Recursive)
        .ok()?;
    Some(debouncer)
}

struct Watch {
    docs_dir: PathBuf,
    shared: Arc<Mutex<Shared>>,
    seen: Seen,
    watcher: Option<Debouncer<RecommendedWatcher>>,
    wake: UnboundedSender<Wake>,
}

impl Watch {
    async fn run(mut self, mut woken: UnboundedReceiver<Wake>) {
        while self.wait_for_work(&mut woken).await {
            self.scan_and_tell().await;
        }
    }

    /// Waits for a wake, or for the next re-arm tick while the bundle is still
    /// missing. The tick is the only thing that can notice a bundle created
    /// after the listen: with no watcher there is nothing to deliver a wake, so
    /// a watcher's absence must not turn into a wait for someone else to speak.
    async fn wait_for_work(&mut self, woken: &mut UnboundedReceiver<Wake>) -> bool {
        let mut recheck = tokio::time::interval(RECHECK);
        recheck.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                wake = woken.recv() => {
                    let Some(wake) = wake else { return false };
                    if matches!(wake, Wake::Write) {
                        tokio::time::sleep(WINDOW).await;
                    }
                    while woken.try_recv().is_ok() {}
                    return true;
                }
                _ = recheck.tick(), if self.watcher.is_none() => {
                    if self.rearm() {
                        return true;
                    }
                }
            }
        }
    }

    /// Builds the watcher now that the bundle exists, reporting whether the scan
    /// is worth running; the held one is never rebuilt, so a bundle that vanishes
    /// mid-session keeps the watcher that still watches its inode.
    fn rearm(&mut self) -> bool {
        if self.watcher.is_some() {
            return false;
        }
        self.watcher = watcher(&self.docs_dir, &self.wake);
        self.watcher.is_some()
    }

    /// Scans the bundle and tells the listeners what differs from the last scan.
    async fn scan_and_tell(&mut self) {
        let dir = self.docs_dir.clone();
        let Ok(now) = tokio::task::spawn_blocking(move || scan(&dir)).await else {
            return;
        };
        let changes = changes(&self.seen, &now);
        self.seen = now;
        self.tell_all(&changes).await;
    }

    /// Tells every listener, then drops those whose channel has closed.
    async fn tell_all(&self, changes: &Changes) {
        let listeners = locked(&self.shared).listeners.clone();
        let mut closed = Vec::new();
        for listener in &listeners {
            if !listener.tell(changes).await {
                closed.push(listener.key.clone());
            }
        }
        if !closed.is_empty() {
            depart(&self.shared, |all| all.retain(|l| !closed.contains(&l.key)));
        }
    }
}
