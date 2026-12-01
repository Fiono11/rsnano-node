//! RAI: the map of one layer of a certified state. A state without a base
//! holds every entry in a persistent map, shared by the states laid over it
//! and by the next epoch's base, which copies it in constant time. A state
//! laid over a base holds only what the epoch changed, few entries read
//! often, in an ordinary map, which looks up and ranges faster.

use std::{
    collections::{BTreeMap, btree_map},
    ops::RangeBounds,
};

use imbl::{OrdMap, ordmap, shared_ptr::DefaultSharedPtr};

#[derive(Clone, Debug)]
pub(crate) enum LayerMap<K: Ord + Clone, V: Clone> {
    /// Every entry of a state without a base
    Shared(OrdMap<K, V>),
    /// The changes of a state laid over a base
    Local(BTreeMap<K, V>),
}

impl<K: Ord + Clone, V: Clone> Default for LayerMap<K, V> {
    fn default() -> Self {
        Self::Shared(OrdMap::new())
    }
}

impl<K: Ord + Clone, V: Clone> LayerMap<K, V> {
    pub fn local() -> Self {
        Self::Local(BTreeMap::new())
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        match self {
            Self::Shared(map) => map.get(key),
            Self::Local(map) => map.get(key),
        }
    }

    pub fn contains_key(&self, key: &K) -> bool {
        match self {
            Self::Shared(map) => map.contains_key(key),
            Self::Local(map) => map.contains_key(key),
        }
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        match self {
            Self::Shared(map) => map.insert(key, value),
            Self::Local(map) => map.insert(key, value),
        }
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        match self {
            Self::Shared(map) => map.remove(key),
            Self::Local(map) => map.remove(key),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Shared(map) => map.len(),
            Self::Local(map) => map.len(),
        }
    }

    pub fn iter(&self) -> LayerIter<'_, K, V> {
        match self {
            Self::Shared(map) => LayerIter::Shared(map.iter()),
            Self::Local(map) => LayerIter::Local(map.iter()),
        }
    }

    pub fn range(&self, range: impl RangeBounds<K>) -> LayerRange<'_, K, V> {
        match self {
            Self::Shared(map) => LayerRange::Shared(map.range(range)),
            Self::Local(map) => LayerRange::Local(map.range(range)),
        }
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(key, _)| key)
    }

    /// The same entries in a persistent map
    pub fn into_shared(self) -> OrdMap<K, V> {
        match self {
            Self::Shared(map) => map,
            Self::Local(map) => map.into_iter().collect(),
        }
    }
}

impl<'a, K: Ord + Clone, V: Clone> IntoIterator for &'a LayerMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = LayerIter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub(crate) enum LayerIter<'a, K, V> {
    Shared(ordmap::Iter<'a, K, V, DefaultSharedPtr>),
    Local(btree_map::Iter<'a, K, V>),
}

impl<'a, K: Ord + Clone, V: Clone> Iterator for LayerIter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Shared(iter) => iter.next(),
            Self::Local(iter) => iter.next(),
        }
    }
}

pub(crate) enum LayerRange<'a, K, V> {
    Shared(ordmap::RangedIter<'a, K, V, DefaultSharedPtr>),
    Local(btree_map::Range<'a, K, V>),
}

impl<'a, K: Ord + Clone, V: Clone> Iterator for LayerRange<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Shared(iter) => iter.next(),
            Self::Local(iter) => iter.next(),
        }
    }
}

/// RAI: a map that only grows, laid out in two layers: the shared history
/// in a persistent map, which a copy shares, and the entries added since
/// the last merge in an ordinary map, which the hot lookups of a derivation
/// hit. A copy costs the recent layer, which is merged into the history once
/// it holds `MERGE_AT` entries.
#[derive(Clone, Debug)]
pub(crate) struct TwoLayerMap<K: Ord + Clone, V: Clone> {
    shared: OrdMap<K, V>,
    /// Overrides `shared` where both hold a key
    recent: BTreeMap<K, V>,
    len: usize,
}

impl<K: Ord + Clone, V: Clone> TwoLayerMap<K, V> {
    pub const MERGE_AT: usize = 1 << 16;

    pub fn get(&self, key: &K) -> Option<&V> {
        self.recent.get(key).or_else(|| self.shared.get(key))
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.recent.contains_key(key) || self.shared.contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// The value held at the key before, if any
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let held = self.get(&key).cloned();
        if held.is_none() {
            self.len += 1;
        }
        self.recent.insert(key, value);
        if self.recent.len() >= Self::MERGE_AT {
            for (key, value) in std::mem::take(&mut self.recent) {
                self.shared.insert(key, value);
            }
        }
        held
    }

    /// The entry with the greatest key in a range
    pub fn last_in(&self, range: impl RangeBounds<K> + Clone) -> Option<(&K, &V)> {
        let shared = self.shared.range(range.clone()).next_back();
        let recent = self.recent.range(range).next_back();
        match (shared, recent) {
            (Some(shared), Some(recent)) if shared.0 > recent.0 => Some(shared),
            (_, Some(recent)) => Some(recent),
            (shared, None) => shared,
        }
    }

    pub fn iter(&self) -> TwoLayerIter<'_, K, V> {
        self.range(..)
    }

    pub fn range(&self, range: impl RangeBounds<K> + Clone) -> TwoLayerIter<'_, K, V> {
        TwoLayerIter {
            shared: self.shared.range(range.clone()).peekable(),
            recent: self.recent.range(range).peekable(),
        }
    }
}

impl<K: Ord + Clone, V: Clone> Default for TwoLayerMap<K, V> {
    fn default() -> Self {
        Self {
            shared: OrdMap::new(),
            recent: BTreeMap::new(),
            len: 0,
        }
    }
}

impl<K: Ord + Clone, V: Clone + PartialEq> PartialEq for TwoLayerMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<K: Ord + Clone, V: Clone + Eq> Eq for TwoLayerMap<K, V> {}

impl<K: Ord + Clone, V: Clone> std::ops::Index<&K> for TwoLayerMap<K, V> {
    type Output = V;

    fn index(&self, key: &K) -> &V {
        self.get(key).expect("key held")
    }
}

impl<K: Ord + Clone, V: Clone> FromIterator<(K, V)> for TwoLayerMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let shared: OrdMap<K, V> = iter.into_iter().collect();
        Self {
            len: shared.len(),
            shared,
            recent: BTreeMap::new(),
        }
    }
}

impl<'a, K: Ord + Clone, V: Clone> IntoIterator for &'a TwoLayerMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = TwoLayerIter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The entries of both layers in key order, the recent one where both hold
/// a key
pub(crate) struct TwoLayerIter<'a, K, V> {
    shared: std::iter::Peekable<ordmap::RangedIter<'a, K, V, DefaultSharedPtr>>,
    recent: std::iter::Peekable<btree_map::Range<'a, K, V>>,
}

impl<'a, K: Ord + Clone, V: Clone> Iterator for TwoLayerIter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        match (self.shared.peek(), self.recent.peek()) {
            (None, None) => None,
            (Some(_), None) => self.shared.next(),
            (None, Some(_)) => self.recent.next(),
            (Some((shared, _)), Some((recent, _))) => {
                if shared < recent {
                    self.shared.next()
                } else {
                    if shared == recent {
                        self.shared.next();
                    }
                    self.recent.next()
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_layouts_hold_and_range_alike() {
        let mut shared: LayerMap<u32, u32> = LayerMap::default();
        let mut local: LayerMap<u32, u32> = LayerMap::local();
        for key in [5, 1, 3, 9, 7] {
            shared.insert(key, key * 10);
            local.insert(key, key * 10);
        }
        shared.remove(&3);
        local.remove(&3);
        let collect =
            |map: &LayerMap<u32, u32>| map.range(2..=8).map(|(k, v)| (*k, *v)).collect::<Vec<_>>();
        assert_eq!(collect(&shared), vec![(5, 50), (7, 70)]);
        assert_eq!(collect(&shared), collect(&local));
        assert_eq!(shared.len(), 4);
        assert_eq!(local.get(&9), Some(&90));
        assert!(!shared.contains_key(&3));
        let owned = |map: OrdMap<u32, u32>| map.into_iter().collect::<Vec<_>>();
        assert_eq!(owned(local.into_shared()), owned(shared.into_shared()));
    }

    #[test]
    fn a_two_layer_map_reads_as_one_across_a_merge() {
        let mut layered: TwoLayerMap<u64, u64> = (0..10).map(|k| (k * 2, k)).collect();
        let mut plain = BTreeMap::new();
        for k in 0..10 {
            plain.insert(k * 2, k);
        }
        for k in 0..(TwoLayerMap::<u64, u64>::MERGE_AT as u64 + 5) {
            let key = k * 3 % 1000;
            assert_eq!(layered.insert(key, k), plain.insert(key, k));
        }
        assert_eq!(layered.len(), plain.len());
        assert!(layered.iter().eq(plain.iter()));
        assert!(layered.range(100..=300).eq(plain.range(100..=300)));
        assert_eq!(layered.get(&4), plain.get(&4));
        let copy = layered.clone();
        assert_eq!(copy, layered);
    }
}
