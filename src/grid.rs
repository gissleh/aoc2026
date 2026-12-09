use crate::search::SearchSpace;
use num::cast::AsPrimitive;
use num::{Bounded, FromPrimitive};
use std::ops::{Index, IndexMut};

pub trait Grid<C, T>: Index<usize, Output = T> + Index<(C, C), Output = T> {
    fn size(&self) -> (C, C);
    fn row(&self, y: C) -> &[T];
}

pub trait GridMut<C, T>: Grid<C, T> + IndexMut<(C, C)> {
    fn row_mut(&mut self, y: C) -> &mut [T];
}

#[derive(Clone)]
pub struct VecGrid<C, T> {
    size: (C, C),
    width: usize,
    data: Vec<T>,
}

impl<C, T> Index<(C, C)> for VecGrid<C, T>
where
    C: AsPrimitive<usize>,
{
    type Output = T;

    #[inline]
    fn index(&self, (x, y): (C, C)) -> &Self::Output {
        #[cfg(debug_assertions)]
        {
            assert!(x.as_() < self.size.0.as_());
            assert!(y.as_() < self.size.1.as_());
        }

        let i = (y.as_() * self.width) + x.as_();
        &self.data[i]
    }
}

impl<C, T> IndexMut<(C, C)> for VecGrid<C, T>
where
    C: AsPrimitive<usize>,
{
    #[inline]
    fn index_mut(&mut self, (x, y): (C, C)) -> &mut Self::Output {
        #[cfg(debug_assertions)]
        {
            assert!(x.as_() < self.size.0.as_());
            assert!(y.as_() < self.size.1.as_());
        }

        let i = (y.as_() * self.width) + x.as_();
        &mut self.data[i]
    }
}

impl<C, T> Index<usize> for VecGrid<C, T>
where
    C: AsPrimitive<usize>,
{
    type Output = T;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl<C, T> Grid<C, T> for VecGrid<C, T>
where
    C: AsPrimitive<usize>,
{
    #[inline]
    fn size(&self) -> (C, C) {
        self.size
    }

    #[inline]
    fn row(&self, y: C) -> &[T] {
        let i = y.as_() * self.width;
        &self.data[i..i + self.width]
    }
}

impl<C, T> GridMut<C, T> for VecGrid<C, T>
where
    C: AsPrimitive<usize>,
{
    #[inline]
    fn row_mut(&mut self, y: C) -> &mut [T] {
        let i = y.as_() * self.width;
        &mut self.data[i..i + self.width]
    }
}

impl<C, T> VecGrid<C, T>
where
    C: AsPrimitive<usize>,
    T: Copy,
{
    #[inline]
    pub fn new_filled(size: (C, C), value: T) -> Self {
        Self {
            data: vec![value; size.0.as_() * size.1.as_()],
            width: size.0.as_(),
            size,
        }
    }
}

impl<C, T> VecGrid<C, T>
where
    C: AsPrimitive<usize>,
    T: Default + Copy,
{
    #[inline]
    pub fn new(size: (C, C)) -> Self {
        Self::new_filled(size, T::default())
    }
}

impl<C, T> VecGrid<C, T> {
    #[inline]
    pub fn data(&self) -> &[T] {
        &self.data
    }
}

impl<C, T> SearchSpace<((C, C), T)> for VecGrid<C, T>
where
    C: Eq + Copy + AsPrimitive<usize>,
    T: Ord + Eq + Copy + Bounded,
{
    #[inline]
    fn reset_space(&mut self) {
        self.data.fill(T::max_value())
    }

    #[inline]
    fn is_seen(&self, value: &((C, C), T)) -> bool {
        self[value.0] < value.1
    }

    #[inline]
    fn mark_seen(&mut self, value: ((C, C), T)) -> bool {
        let cell = &mut self[value.0];
        if *cell < value.1 {
            *cell = value.1;
            true
        } else {
            false
        }
    }
}

pub struct RawGrid<'d, C> {
    size: (C, C),
    width: usize,
    data: &'d [u8],
}

impl<'d, C> RawGrid<'d, C>
where
    C: AsPrimitive<usize> + FromPrimitive,
{
    #[inline]
    pub fn new(data: &'d [u8]) -> Option<Self> {
        let width = data.iter().position(|v| *v == b'\n')?;
        let height = data.len() / (width + 1);

        Some(Self {
            width: width + 1,
            size: (
                C::from_usize(width).unwrap(),
                C::from_usize(height).unwrap(),
            ),
            data,
        })
    }
}

impl<'d, C> Index<(C, C)> for RawGrid<'d, C>
where
    C: AsPrimitive<usize>,
{
    type Output = u8;

    #[inline]
    fn index(&self, index: (C, C)) -> &Self::Output {
        &self.data[index.1.as_() * self.width + index.0.as_()]
    }
}

impl<'d, C> Index<usize> for RawGrid<'d, C>
where
    C: AsPrimitive<usize> + Copy,
{
    type Output = u8;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        let y = index / self.width;
        &self.data[index + y]
    }
}

impl<'d, C> Grid<C, u8> for RawGrid<'d, C>
where
    C: AsPrimitive<usize> + Copy,
{
    #[inline]
    fn size(&self) -> (C, C) {
        self.size
    }

    #[inline]
    fn row(&self, y: C) -> &[u8] {
        let offset = y.as_() * self.width;
        &self.data[offset..offset + (self.width - 1)]
    }
}
