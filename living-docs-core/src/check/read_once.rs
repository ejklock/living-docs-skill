//! A read-once view of a backing store for one `check` run: the first read of
//! a path asks the store, every later read of it hands back the remembered
//! result, so a dozen checks over the same record cost one read.

use crate::store::DocStore;
use std::{cell::RefCell, collections::HashMap, io, path::Path, path::PathBuf};

/// A failed read kept so it can be raised again: the kind, the text every
/// check prints, and the operating-system code that tells a refusal by the
/// store from a refusal by the system.
struct Failure {
    kind: io::ErrorKind,
    text: String,
    os_code: Option<i32>,
}

impl Failure {
    fn of(error: &io::Error) -> Self {
        Self {
            kind: error.kind(),
            text: error.to_string(),
            os_code: error.raw_os_error(),
        }
    }

    fn raise(&self) -> io::Error {
        match self.os_code {
            Some(code) => io::Error::from_raw_os_error(code),
            None => io::Error::new(self.kind, self.text.clone()),
        }
    }
}

/// A [`DocStore`] that remembers each path's read result for its own lifetime.
/// `list` goes straight to the inner store, so it must outlive no write:
/// build it per run, over a store nothing writes meanwhile. A check run never
/// writes, so `write` and `rename` refuse instead of reaching the inner store.
pub(super) struct ReadOnceStore<'a> {
    inner: &'a dyn DocStore,
    seen: RefCell<HashMap<PathBuf, Result<String, Failure>>>,
}

impl<'a> ReadOnceStore<'a> {
    pub(super) fn new(inner: &'a dyn DocStore) -> Self {
        Self {
            inner,
            seen: RefCell::new(HashMap::new()),
        }
    }
}

impl DocStore for ReadOnceStore<'_> {
    fn list(&self, root: &Path) -> io::Result<Vec<PathBuf>> {
        self.inner.list(root)
    }

    fn read(&self, path: &Path) -> io::Result<String> {
        match self.seen.borrow().get(path) {
            Some(Ok(text)) => return Ok(text.clone()),
            Some(Err(failure)) => return Err(failure.raise()),
            None => {}
        }
        let result = self.inner.read(path);
        let kept = result.as_ref().map(String::clone).map_err(Failure::of);
        self.seen.borrow_mut().insert(path.to_path_buf(), kept);
        result
    }

    fn write(&self, _path: &Path, _contents: &str) -> io::Result<()> {
        Err(read_only())
    }

    fn rename(&self, _from: &Path, _to: &Path) -> io::Result<()> {
        Err(read_only())
    }

    crate::store::delegate_repository_reads!(inner);
}

fn read_only() -> io::Error {
    let why = "a check run is read-only: it never writes or renames";
    io::Error::new(io::ErrorKind::PermissionDenied, why)
}

#[cfg(test)]
mod tests;
