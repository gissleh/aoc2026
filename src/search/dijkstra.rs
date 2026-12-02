use super::SearchOrder;
use num::traits::AsPrimitive;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};

pub struct Dijkstra<K, C> {
    heap: BinaryHeap<DijkstraState<K, C>>,
}

impl<K, C> Dijkstra<K, C> {
    #[inline]
    pub fn new() -> Self {
        Self {
            heap: BinaryHeap::new(),
        }
    }

    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            heap: BinaryHeap::with_capacity(capacity),
        }
    }
}

impl<K, C> SearchOrder<(K, C)> for Dijkstra<K, C>
where
    K: Eq,
    C: Eq + Ord,
{
    #[inline]
    fn reset_order(&mut self) {
        self.heap.clear();
    }

    #[inline]
    fn push(&mut self, value: (K, C)) {
        self.heap.push(DijkstraState(value.0, value.1));
    }

    #[inline]
    fn pop(&mut self) -> Option<(K, C)> {
        self.heap.pop().map(|DijkstraState(k, c)| (k, c))
    }
}

#[derive(Debug, Eq, PartialEq)]
struct DijkstraState<K, C>(K, C);

impl<K, C> PartialOrd<Self> for DijkstraState<K, C>
where
    C: Eq + Ord,
    K: Eq,
{
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K, C> Ord for DijkstraState<K, C>
where
    C: Ord + Eq,
    K: Eq,
{
    fn cmp(&self, other: &Self) -> Ordering {
        other.1.cmp(&self.1)
    }
}

/// DialsAlgorithm is an optimized Dijkstra for small weights
pub struct DialsAlgorithm<K, C> {
    offset: usize,
    size: usize,
    buckets: VecDeque<Vec<(K, C)>>,
}

impl<K, C> DialsAlgorithm<K, C>
where
    C: Eq + AsPrimitive<usize>,
{
    pub fn new() -> Self {
        Self {
            offset: 0,
            size: 0,
            buckets: VecDeque::new(),
        }
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            offset: 0,
            size: 0,
            buckets: VecDeque::with_capacity(cap),
        }
    }
}

impl<K, C> SearchOrder<(K, C)> for DialsAlgorithm<K, C>
where
    C: Eq + AsPrimitive<usize>,
{
    #[inline]
    fn reset_order(&mut self) {
        self.offset = 0;
        self.size = 0;
        for bucket in self.buckets.iter_mut() {
            bucket.clear();
        }
    }

    #[inline]
    fn push(&mut self, value: (K, C)) {
        let relative_cost = value.1.as_() - self.offset;
        while relative_cost >= self.buckets.len() {
            self.buckets.push_back(Vec::new());
        }
        self.buckets[relative_cost].push(value);
        self.size += 1;
    }

    fn pop(&mut self) -> Option<(K, C)> {
        if self.size == 0 {
            return None;
        }

        while self.buckets[0].is_empty() {
            self.offset += 1;
            let bucket = self.buckets.pop_front().unwrap();
            self.buckets.push_back(bucket);
        }

        self.size -= 1;

        Some(self.buckets[0].pop().unwrap())
    }
}
