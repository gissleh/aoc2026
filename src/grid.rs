use crate::search::SearchSpace;
use num::cast::AsPrimitive;
use num::{Bounded, FromPrimitive};
use std::ops::{Index, IndexMut};

pub trait Grid<C, T>: Index<(C, C), Output = T> + IndexMut<(C, C)> {
    fn size(&self) -> (C, C);
    fn row(&self, y: C) -> &[T];
    fn row_mut(&mut self, y: C) -> &mut [T];

    fn iter<'s>(&'s self) -> impl Iterator<Item = ((C, C), &'s T)>
    where
        C: AsPrimitive<usize> + FromPrimitive,
        T: 's,
    {
        (0..self.size().1.as_()).flat_map(|y| {
            let y_c = C::from_usize(y).unwrap();

            self.row(y_c)
                .iter()
                .enumerate()
                .map(move |(x, t)| ((C::from_usize(x).unwrap(), y_c), t))
        })
    }
}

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
