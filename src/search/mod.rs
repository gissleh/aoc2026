use fxhash::FxHashMap;
use num::Bounded;
use num::cast::AsPrimitive;
use num::traits::ConstZero;
use std::cmp::Ordering;
use std::collections::hash_map::Entry;
use std::hash::Hash;
use std::marker::PhantomData;
use std::ops::Add;

pub mod bfs;
pub mod dfs;
pub mod dijkstra;

/// SearchOrder is a trait to present the search steps in the correct order depending on the
/// implementation. They shall not enforce has-seen rules, as the push should be guarded at
/// the call site.
pub trait SearchOrder<T> {
    fn reset_order(&mut self);
    fn push(&mut self, value: T);
    fn pop(&mut self) -> Option<T>;

    #[inline]
    fn with_space<S>(self, space: S) -> Search<T, S, Self>
    where
        S: SearchSpace<T>,
        T: Copy,
        Self: Sized,
    {
        Search {
            order: self,
            space,
            spooky_ghost: Default::default(),
        }
    }
}

pub trait SearchSpace<T> {
    fn reset_space(&mut self);
    fn is_seen(&self, t: &T) -> bool;
    fn mark_seen(&mut self, t: T) -> bool;

    #[inline]
    fn with_order<O>(self, order: O) -> Search<T, Self, O>
    where
        O: SearchOrder<T>,
        T: Copy,
        Self: Sized,
    {
        Search {
            order,
            space: self,
            spooky_ghost: Default::default(),
        }
    }
}

impl<K, C> SearchSpace<(K, C)> for FxHashMap<K, C>
where
    K: Eq + Hash + Copy,
    C: Ord + Eq + Copy,
{
    #[inline]
    fn reset_space(&mut self) {
        self.clear();
    }

    #[inline]
    fn is_seen(&self, value: &(K, C)) -> bool {
        match self.get(&value.0) {
            Some(c) => value.1 >= *c,
            None => false,
        }
    }

    #[inline]
    fn mark_seen(&mut self, value: (K, C)) -> bool {
        match self.entry(value.0) {
            Entry::Occupied(mut e) => {
                if value.1 < *e.get() {
                    e.insert(value.1);
                    true
                } else {
                    false
                }
            }
            Entry::Vacant(e) => {
                e.insert(value.1);
                true
            }
        }
    }
}

impl<const N: usize> SearchSpace<usize> for [u32; N] {
    #[inline]
    fn reset_space(&mut self) {
        *self = [0; N];
    }

    #[inline]
    fn is_seen(&self, value: &usize) -> bool {
        let i = *value >> 5;
        #[cfg(debug_assertions)]
        assert!(i < N);
        let b = 1u32 << (*value & 0b11111);
        self[i] & b == b
    }

    #[inline]
    fn mark_seen(&mut self, value: usize) -> bool {
        let i = value >> 5;
        #[cfg(debug_assertions)]
        assert!(i < N);
        let b = 1u32 << (value & 0b11111);
        if self[i] & b == 0 {
            self[i] |= b;
            true
        } else {
            false
        }
    }
}

impl<I, C> SearchSpace<(I, C)> for Vec<C>
where
    I: AsPrimitive<usize>,
    C: Ord + Eq + Copy + Bounded,
{
    #[inline]
    fn reset_space(&mut self) {
        self.fill(C::max_value());
    }

    #[inline]
    fn is_seen(&self, (i, cost): &(I, C)) -> bool {
        self[i.as_()] >= *cost
    }

    #[inline]
    fn mark_seen(&mut self, (i, cost): (I, C)) -> bool {
        let curr = &mut self[i.as_()];
        if cost < *curr {
            *curr = cost;
            true
        } else {
            false
        }
    }
}

pub struct Search<T, S, O>
where
    S: SearchSpace<T>,
    O: SearchOrder<T>,
    T: Copy,
{
    space: S,
    order: O,
    spooky_ghost: PhantomData<T>,
}

impl<T, S, O> Search<T, S, O>
where
    S: SearchSpace<T>,
    O: SearchOrder<T>,
    T: Copy,
{
    #[inline]
    pub fn reset(&mut self) {
        self.space.reset_space();
        self.order.reset_order();
    }

    #[inline]
    pub fn is_seen(&self, t: &T) -> bool {
        self.space.is_seen(t)
    }

    #[inline]
    pub fn push(&mut self, t: T) -> bool {
        if self.space.mark_seen(t) {
            self.order.push(t);
            true
        } else {
            false
        }
    }

    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        self.order.pop()
    }
}

#[derive(Copy, Clone)]
pub struct CH<C>(pub C, pub C);

impl<C> AsPrimitive<usize> for CH<C>
where
    C: AsPrimitive<usize>,
{
    #[inline(always)]
    fn as_(self) -> usize {
        self.0.as_() + self.1.as_()
    }
}

impl<C> Bounded for CH<C>
where
    C: Bounded + ConstZero,
{
    #[inline]
    fn min_value() -> Self {
        Self(C::min_value(), C::ZERO)
    }

    #[inline]
    fn max_value() -> Self {
        Self(C::max_value(), C::ZERO)
    }
}

impl<C> Eq for CH<C> where C: Add<C, Output = C> + Eq + Ord + Copy {}

impl<C> PartialEq<Self> for CH<C>
where
    C: Add<C, Output = C> + Eq + Ord + Copy,
{
    fn eq(&self, other: &Self) -> bool {
        self.0 + self.1 == other.0 + other.1
    }
}

impl<C> PartialOrd<Self> for CH<C>
where
    C: Add<C, Output = C> + Eq + Ord + Copy,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<C> Ord for CH<C>
where
    C: Add<C, Output = C> + Eq + Ord + Copy,
{
    fn cmp(&self, other: &Self) -> Ordering {
        (self.0 + self.1).cmp(&(other.0 + other.1))
    }
}
