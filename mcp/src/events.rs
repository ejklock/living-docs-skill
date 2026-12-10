//! Change events for resource subscribers.
//!
//! While a listener (a `subscriptions/listen` stream or, through
//! `legacy_subscriptions`, a `resources/subscribe` session) asks for a
//! resource notification, one task per bundle keeps the fingerprints of the
//! records in force and reports what differs between its scans; the task and
//! its watcher live in [`watch`]. This module holds who is listening, starts
//! that task for the first listener and stops it with the last, wakes it after
//! a server write, and decides which of the events each listener asked for.

use crate::legacy_subscriptions::{Channel, Key};
use rmcp::model::SubscriptionFilter;
use rmcp::service::SubscriptionContext;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};
use tokio::task::JoinHandle;

mod watch;

/// What one scan found different from the last: whether the set of records
/// changed, and the URIs whose file changed.
pub(super) struct Changes {
    pub(super) list: bool,
    pub(super) updated: Vec<String>,
}

/// Whether a filter asks for anything this server can send as a resource
/// change. An empty subscription list is a client asking for list changes only,
/// never a client asking for nothing.
fn wants_resources(filter: &SubscriptionFilter) -> bool {
    filter.resources_list_changed == Some(true) || filter.resource_subscriptions.is_some()
}

#[derive(Clone)]
pub(crate) struct Listener {
    pub(crate) key: Key,
    pub(crate) accepted: SubscriptionFilter,
    pub(crate) channel: Channel,
}

impl Listener {
    /// Sends what this listener asked for; false once its channel has closed.
    async fn tell(&self, changes: &Changes) -> bool {
        let list = changes.list && self.accepted.resources_list_changed == Some(true);
        let subscribed = self
            .accepted
            .resource_subscriptions
            .as_deref()
            .unwrap_or(&[]);
        let mut open = !list || self.channel.list_changed().await;
        for uri in changes
            .updated
            .iter()
            .filter(|uri| subscribed.contains(uri))
        {
            open &= self.channel.updated(uri).await;
        }
        open
    }
}

/// Why the task woke. A watcher result has already waited out [`WINDOW`] in
/// the debouncer; a server write has not, so the task waits it out before it
/// scans and a burst of writes is reported once.
enum Wake {
    Write,
    Watched,
}

/// The running task and the way to wake it.
struct Running {
    wake: UnboundedSender<Wake>,
    task: JoinHandle<()>,
}

#[derive(Default)]
struct Shared {
    listeners: Vec<Listener>,
    running: Option<Running>,
}

fn locked(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The resource listeners of one bundle server.
#[derive(Clone)]
pub(crate) struct Events {
    docs_dir: PathBuf,
    shared: Arc<Mutex<Shared>>,
}

/// Keeps a listener registered; dropping it ends the listener, and the last
/// one stops the watcher.
struct Registration {
    key: Key,
    shared: Arc<Mutex<Shared>>,
}

impl Drop for Registration {
    fn drop(&mut self) {
        depart(&self.shared, |listeners| {
            listeners.retain(|listener| listener.key != self.key);
        });
    }
}

/// Removes listeners with `leave`; the last one out stops the task.
fn depart(shared: &Mutex<Shared>, leave: impl FnOnce(&mut Vec<Listener>)) {
    let mut shared = locked(shared);
    leave(&mut shared.listeners);
    if shared.listeners.is_empty() {
        if let Some(running) = shared.running.take() {
            running.task.abort();
        }
    }
}

impl Events {
    pub(crate) fn new(docs_dir: &Path) -> Self {
        Self {
            docs_dir: docs_dir.to_path_buf(),
            shared: Arc::default(),
        }
    }

    /// Holds one established listen until it is cancelled or the connection
    /// ends, delivering what it asked for while it lasts.
    pub(crate) async fn attend(&self, context: SubscriptionContext) {
        let _registration = wants_resources(context.accepted()).then(|| {
            let key = Key::Listen(context.sink().id().clone());
            let listener = Listener {
                key: key.clone(),
                accepted: context.accepted().clone(),
                channel: Channel::Listen(context.sink().clone()),
            };
            self.register(|listeners| listeners.push(listener));
            Registration {
                key,
                shared: self.shared.clone(),
            }
        });
        context.cancelled().await;
    }

    /// Ends the listeners `leave` removes, and the task with the last one.
    pub(crate) fn depart(&self, leave: impl FnOnce(&mut Vec<Listener>)) {
        depart(&self.shared, leave);
    }

    /// Wakes the task after a call that may have written to the bundle.
    pub(crate) fn wrote(&self) {
        if let Some(running) = &locked(&self.shared).running {
            let _ = running.wake.send(Wake::Write);
        }
    }

    /// Adds listeners with `add` and, for the first one, starts the task. The
    /// first scan runs with the lock released, so a second listener never
    /// waits on it, and without yielding, so the baseline is taken before the
    /// client's next request is served; a blocking-pool scan would race an
    /// edit made right after the listen is acknowledged and miss it.
    pub(crate) fn register(&self, add: impl FnOnce(&mut Vec<Listener>)) {
        let first = {
            let mut shared = locked(&self.shared);
            add(&mut shared.listeners);
            shared.running.is_none()
        };
        if first {
            let running = self.start();
            let mut shared = locked(&self.shared);
            match shared.running {
                None => shared.running = Some(running),
                Some(_) => running.task.abort(),
            }
        }
    }

    /// Starts the task of this bundle, which builds its watcher before the
    /// first scan and takes the baseline as it starts.
    fn start(&self) -> Running {
        let (wake, woken) = unbounded_channel();
        Running {
            task: watch::start(
                self.shared.clone(),
                self.docs_dir.clone(),
                wake.clone(),
                woken,
            ),
            wake,
        }
    }
}
