use fxhash::{FxBuildHasher, FxHashMap};
use num::FromPrimitive;
use num::traits::AsPrimitive;
use std::collections::hash_map::Entry;
use std::hash::Hash;

pub trait Graph<I> {
    fn size(&self) -> usize;
    fn edges(&self, index: I) -> &[I];
    fn connect(&mut self, from: I, to: I);
    fn is_connected(&self, from: I, to: I) -> bool;
}

pub struct KeyGraph<K, I, W> {
    map: FxHashMap<K, I>,
    keys: Vec<K>,
    edges: Vec<Vec<I>>,
    edge_weights: Vec<Vec<W>>,
}

impl<K, I, W> KeyGraph<K, I, W>
where
    K: Eq + Copy + Hash,
    I: Eq + Copy + AsPrimitive<usize> + FromPrimitive,
    W: Copy,
{
    #[inline]
    pub fn key(&self, index: I) -> K {
        self.keys[index.as_()]
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    #[inline]
    pub fn find(&self, key: K) -> Option<I> {
        self.map.get(&key).copied()
    }

    #[inline]
    pub fn edges(&self, index: I) -> &[I] {
        &self.edges[index.as_()]
    }

    #[inline]
    pub fn edge_weights(&self, index: I) -> &[W] {
        &self.edge_weights[index.as_()]
    }

    #[inline]
    pub fn ensure(&mut self, key: K) -> I {
        match self.map.entry(key) {
            Entry::Occupied(e) => *e.get(),
            Entry::Vacant(e) => {
                let res = I::from_usize(self.keys.len()).unwrap();
                e.insert(res);
                self.keys.push(key);
                self.edges.push(Vec::new());
                res
            }
        }
    }

    #[inline]
    pub fn ensure_connection(&mut self, from: K, to: K, weight: W) {
        let from = self.ensure(from);
        let to = self.ensure(to);
        self.connect(from, to, weight);
    }

    #[inline]
    pub fn connect(&mut self, from: I, to: I, weight: W) {
        self.edges[from.as_()].push(to);
        self.edge_weights[from.as_()].push(weight);
    }

    #[inline]
    pub fn find_connection_by_keys(&mut self, from: K, to: K) -> Option<W> {
        let from_index = self.find(from)?;
        let to_index = if from != to {
            self.find(to)?
        } else {
            from_index
        };
        self.find_connection(from_index, to_index)
    }

    #[inline]
    pub fn find_connection(&mut self, from: I, to: I) -> Option<W> {
        let edges_index = from.as_();
        self.edges[edges_index]
            .iter()
            .position(|existing_to| to == *existing_to)
            .map(|pos| self.edge_weights[edges_index][pos])
    }

    #[inline]
    pub fn new() -> Self {
        Self {
            map: FxHashMap::default(),
            edges: Vec::new(),
            edge_weights: Vec::new(),
            keys: Vec::new(),
        }
    }

    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            map: FxHashMap::with_capacity_and_hasher(capacity, FxBuildHasher::default()),
            keys: Vec::with_capacity(capacity),
            edges: Vec::with_capacity(capacity),
            edge_weights: Vec::with_capacity(capacity),
        }
    }
}

pub struct FixedGraph<I, W> {
    edges: Vec<Vec<(I, W)>>,
}

impl<I, W> FixedGraph<I, W>
where
    I: Default + Eq + Copy + FromPrimitive + AsPrimitive<usize>,
    W: Copy,
{
    #[inline]
    pub fn edges(&self, index: I) -> impl Iterator<Item = I> {
        self.edges[index.as_()].iter().map(|(i, _)| i).copied()
    }

    #[inline]
    pub fn weighted_edges(&self, index: I) -> impl Iterator<Item = (I, W)> {
        self.edges[index.as_()].iter().copied()
    }

    #[inline]
    pub fn connect(&mut self, from: I, to: I, weight: W) {
        self.edges[from.as_()].push((to, weight));
    }

    #[inline]
    pub fn find_connection(&mut self, from: I, to: I) -> Option<W> {
        self.edges[from.as_()]
            .iter()
            .find(|(existing_to, _)| to == *existing_to)
            .map(|(_, weight)| *weight)
    }

    #[inline]
    pub fn new(size: usize) -> Self {
        Self {
            edges: vec![Vec::new(); size],
        }
    }
}

pub struct FixedUnweightedGraph<I> {
    edges: Vec<Vec<I>>,
}

impl<I> Graph<I> for FixedUnweightedGraph<I>
where
    I: Default + Eq + Copy + FromPrimitive + AsPrimitive<usize>,
{
    #[inline]
    fn size(&self) -> usize {
        self.edges.len()
    }

    #[inline]
    fn edges(&self, index: I) -> &[I] {
        &self.edges[index.as_()]
    }

    #[inline]
    fn connect(&mut self, from: I, to: I) {
        self.edges[from.as_()].push(to);
    }

    #[inline]
    fn is_connected(&self, from: I, to: I) -> bool {
        self.edges[from.as_()]
            .iter()
            .find(|existing_to| to == **existing_to)
            .is_some()
    }
}

impl<I> FixedUnweightedGraph<I>
where
    I: Default + Eq + Copy + FromPrimitive + AsPrimitive<usize>,
{
    #[inline]
    pub fn new(size: usize) -> Self {
        Self {
            edges: vec![Vec::new(); size],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::FixedUCWordKey;

    #[test]
    fn fixed_graph_letter_key() {
        const AA: FixedUCWordKey<2> = FixedUCWordKey::new_2(*b"AA");
        const BB: FixedUCWordKey<2> = FixedUCWordKey::new_2(*b"BB");
        const ZZ: FixedUCWordKey<2> = FixedUCWordKey::new_2(*b"ZZ");

        let mut fg = FixedGraph::new(FixedUCWordKey::<2>::SIZE);
        fg.connect(AA, ZZ, 16u32);
        fg.connect(AA, BB, 18u32);
        fg.connect(ZZ, AA, 27u32);

        assert_eq!(fg.find_connection(AA, BB), Some(18u32));
        assert_eq!(fg.find_connection(AA, ZZ), Some(16u32));
        assert_eq!(fg.find_connection(AA, BB), Some(18u32));
        assert_eq!(fg.find_connection(ZZ, AA), Some(27u32));
        assert_eq!(fg.find_connection(BB, AA), None);
    }
}
