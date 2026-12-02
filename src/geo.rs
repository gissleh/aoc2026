use std::ops::{Add, Shr, Sub};
use std::simd::cmp::SimdOrd;
use std::simd::num::SimdUint;
use std::simd::{Simd, SimdElement};

pub trait ManhattanDistance {
    type Output;
    fn manhattan_distance(&self, other: &Self) -> Self::Output;
}

impl<N> ManhattanDistance for (N, N)
where
    N: SimdElement + Add<Output = N>,
    Simd<N, 2>: SimdOrd,
    Simd<N, 2>: Sub<Output = Simd<N, 2>>,
{
    type Output = N;

    #[inline]
    fn manhattan_distance(&self, other: &Self) -> Self::Output {
        let a = Simd::from_array([self.0, self.1]);
        let b = Simd::from_array([other.0, other.1]);
        let min = a.simd_min(b);
        let max = a.simd_max(b);
        let diff = max.sub(min);
        diff[0] + diff[1]
    }
}

impl<N> ManhattanDistance for (N, N, N)
where
    N: SimdElement + Add<Output = N>,
    Simd<N, 3>: SimdOrd,
    Simd<N, 3>: Sub<Output = Simd<N, 3>>,
{
    type Output = N;

    #[inline]
    fn manhattan_distance(&self, other: &Self) -> Self::Output {
        let a = Simd::from_array([self.0, self.1, self.2]);
        let b = Simd::from_array([other.0, other.1, other.2]);
        let min = a.simd_min(b);
        let max = a.simd_max(b);
        let diff = max.sub(min);
        diff[0] + diff[1] + diff[2]
    }
}

impl<N> ManhattanDistance for (N, N, N, N)
where
    N: SimdElement + Add<Output = N>,
    Simd<N, 4>: SimdOrd,
    Simd<N, 4>: Sub<Output = Simd<N, 4>>,
{
    type Output = N;

    #[inline]
    fn manhattan_distance(&self, other: &Self) -> Self::Output {
        let a = Simd::from_array([self.0, self.1, self.2, self.3]);
        let b = Simd::from_array([other.0, other.1, other.2, other.3]);
        let min = a.simd_min(b);
        let max = a.simd_max(b);
        let diff = max.sub(min);
        diff[0] + diff[1] + diff[2] + diff[3]
    }
}

impl<const M: usize, N> ManhattanDistance for [N; M]
where
    N: SimdElement + Add<Output = N>,
    Simd<N, M>: SimdOrd + SimdUint<Scalar = N>,
    Simd<N, M>: Sub<Output = Simd<N, M>>,
{
    type Output = N;

    #[inline]
    fn manhattan_distance(&self, other: &Self) -> Self::Output {
        let a = Simd::from_array(*self);
        let b = Simd::from_array(*other);
        let min = a.simd_min(b);
        let max = a.simd_max(b);
        max.sub(min).reduce_sum()
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Cube<T>(pub [T; 3], pub [T; 3]);

impl<T> Cube<T>
where
    T: Copy + Shr<u32, Output = T> + Add<Output = T> + Sub<Output = T>,
{
    #[inline]
    pub fn split_into_eights(&self) -> [Self; 8] {
        let lbt = self.0; // left-back-top
        let ccc = [
            self.0[0] + ((self.1[0] - self.0[0]) >> 2),
            self.0[1] + ((self.1[1] - self.0[1]) >> 2),
            self.0[2] + ((self.1[2] - self.0[2]) >> 2),
        ];
        let rfb = self.1; // right-front-bottom
        let cbt = [ccc[0], lbt[1], lbt[2]];
        let lct = [lbt[0], ccc[1], lbt[2]];
        let cct = [ccc[0], ccc[1], lbt[2]];
        let cfc = [ccc[0], rfb[1], ccc[2]];
        let rfc = [rfb[0], rfb[1], ccc[2]];
        let ccb = [ccc[0], ccc[1], rfb[2]];
        let rcb = [rfb[0], ccc[1], rfb[2]];
        let cfb = [ccc[0], rfb[1], rfb[2]];
        let lbc = [lbt[0], lbt[1], ccc[2]];
        let lcc = [lbt[0], ccc[1], ccc[2]];
        let rcc = [rfb[0], ccc[1], ccc[2]];
        let cbc = [ccc[0], lbt[1], ccc[2]];

        [
            Self(lbt, ccc),
            Self(cbt, rcc),
            Self(lct, cfc),
            Self(cct, rfc),
            Self(lbc, ccb),
            Self(cbc, rcb),
            Self(lcc, cfb),
            Self(ccc, rfb),
        ]
    }
}

impl<T> Cube<T>
where
    T: Ord,
{
    pub fn contains(&self, other: &Cube<T>) -> bool {
        self.0[0] >= other.1[0]
            && self.0[1] >= other.1[1]
            && self.0[2] >= other.1[2]
            && self.1[0] < other.1[0]
            && self.1[1] < other.1[1]
            && self.1[2] < other.1[2]
    }
}
