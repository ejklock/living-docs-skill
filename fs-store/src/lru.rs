//! A small least-recently-used cache for values that are costly to load, such
//! as one commit's tree listing.

/// At most `limit` keyed values; the least recently used one is dropped first.
#[derive(Debug)]
pub(crate) struct Lru<V> {
    limit: usize,
    entries: Vec<(String, V)>,
}

impl<V: Clone> Lru<V> {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            limit,
            entries: Vec::new(),
        }
    }

    /// The value kept for `key`, marked as the most recently used, else what
    /// `load` returns, kept in its place. A `None` from `load` is returned and
    /// kept nowhere, so a later call loads again.
    pub(crate) fn get_or_insert(
        &mut self,
        key: &str,
        load: impl FnOnce() -> Option<V>,
    ) -> Option<V> {
        if let Some(at) = self.entries.iter().position(|(kept, _)| kept == key) {
            let hit = self.entries.remove(at);
            let value = hit.1.clone();
            self.entries.push(hit);
            return Some(value);
        }
        let value = load()?;
        if self.entries.len() >= self.limit {
            self.entries.remove(0);
        }
        self.entries.push((key.to_owned(), value.clone()));
        Some(value)
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_counting(cache: &mut Lru<u32>, key: &str, loads: &mut u32) -> Option<u32> {
        cache.get_or_insert(key, || {
            *loads += 1;
            Some(*loads)
        })
    }

    #[test]
    fn more_distinct_keys_than_the_limit_never_exceed_the_limit() {
        let mut cache = Lru::new(16);
        let mut loads = 0;
        for key in 0..40 {
            load_counting(&mut cache, &key.to_string(), &mut loads);
            assert!(cache.len() <= 16, "{} entries", cache.len());
        }
        assert_eq!(cache.len(), 16);
    }

    #[test]
    fn a_touched_key_survives_while_the_least_recently_used_is_evicted() {
        let mut cache = Lru::new(3);
        let mut loads = 0;
        for key in ["a", "b", "c"] {
            load_counting(&mut cache, key, &mut loads);
        }
        load_counting(&mut cache, "a", &mut loads);
        load_counting(&mut cache, "d", &mut loads);
        assert_eq!(loads, 4, "a hit loads nothing");
        load_counting(&mut cache, "a", &mut loads);
        assert_eq!(loads, 4, "the touched key was kept");
        load_counting(&mut cache, "b", &mut loads);
        assert_eq!(loads, 5, "the least recently used key was evicted");
    }

    #[test]
    fn a_hit_returns_the_kept_value_without_loading() {
        let mut cache = Lru::new(2);
        let mut loads = 0;
        let first = load_counting(&mut cache, "a", &mut loads);
        let again = load_counting(&mut cache, "a", &mut loads);
        assert_eq!((first, again, loads), (Some(1), Some(1), 1));
    }

    #[test]
    fn a_failed_load_is_not_kept_and_loads_again() {
        let mut cache: Lru<u32> = Lru::new(2);
        assert_eq!(cache.get_or_insert("a", || None), None);
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.get_or_insert("a", || Some(7)), Some(7));
    }
}
