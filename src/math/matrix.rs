use num_traits::{ConstZero, Signed};
use std::fmt::{Debug, Display, Formatter};
use std::ops::{AddAssign, Index, IndexMut, Neg};

#[derive(Clone, Eq, PartialEq)]
pub struct Matrix<const W: usize, T>(pub Vec<[T; W]>);

impl<const W: usize, T> Default for Matrix<W, T> where T: Default + Copy {
    #[inline]
    fn default() -> Self {
        Self(vec![[T::default(); W]; 0])
    }
}

impl<const W: usize, T> Debug for Matrix<W, T>
where
    Self: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f)?;
        Display::fmt(self, f)
    }
}

impl<const W: usize, T> Display for Matrix<W, T>
where
    T: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.0.len() {
            for x in 0..W {
                write!(f, "{:4}", self[(x, y)])?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl<const W: usize, T> Matrix<W, T> where T: Copy {
    #[inline]
    pub fn map<F: Fn(T) -> T2, T2>(self, f: F) -> Matrix<W, T2> {
        Matrix::<W, T2>(self.0.iter().map(|a| a.map(|v| f(v))).collect())
    }

    #[inline]
    pub fn rows(&self) -> impl Iterator<Item = &[T; W]> {
        self.0.iter()
    }
}

impl<const W: usize, T> Matrix<W, T>
where
    T: Neg<Output = T> + Copy + PartialOrd + AddAssign + ConstZero + Signed,
{
    pub fn gauss_jordan_elimination<ZF: Fn(T) -> bool>(&mut self, rhs_cols: usize, zf: ZF) {
        // Thanks for the pseudocode, Google AI (– and Wikipedia as well)
        let mut sc = 0;
        let mut sr = 0;
        let num_rows = self.0.len();
        let num_cols = W - rhs_cols;

        while sc < num_cols && sr < num_rows {
            let max_row = (sr..num_rows).fold(sr, |by, y| {
                if self[(sc, y)].abs() < self[(sc, by)].abs() {
                    by
                } else {
                    y
                }
            });
            if !zf(self[(sc, max_row)]) {
                self.swap_rows(sr, max_row);

                // Normalize pivot row
                let factor = self[(sc, sr)];
                self[sr] = self[sr].map(|v| v / factor);

                // Eliminate other entries in pivot column
                for y in 0..num_rows {
                    if y == sr {
                        continue;
                    }

                    let f = self[(sc, y)];
                    self.add_row(y, sr, -f);
                }

                sr += 1;
            }

            sc += 1;
        }
    }


    pub fn add_row(&mut self, dr: usize, sr: usize, fac: T) {
        if fac != T::ZERO {
            for i in 0..W {
                let sri = self[sr][i];
                self[dr][i] += sri * fac;
            }
        }
    }

    pub fn swap_rows(&mut self, y1: usize, y2: usize) {
        if y1 != y2 {
            let tmp = self.0[y1];
            self.0[y1] = self.0[y2];
            self.0[y2] = tmp;
        }
    }

    pub fn push_row<const N: usize>(&mut self, cols: [(usize, T); N]) {
        let mut row = [T::ZERO; W];
        for (x, v) in cols {
            row[x] = v;
        }
        self.0.push(row);
    }
}

impl<const W: usize, T> Index<(usize, usize)> for Matrix<W, T> {
    type Output = T;

    #[inline]
    fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
        &self.0[y][x]
    }
}

impl<const W: usize, T> IndexMut<(usize, usize)> for Matrix<W, T> {
    #[inline]
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
        &mut self.0[y][x]
    }
}

impl<const W: usize, T> Index<usize> for Matrix<W, T> {
    type Output = [T; W];

    #[inline]
    fn index(&self, y: usize) -> &Self::Output {
        &self.0[y]
    }
}

impl<const W: usize, T> IndexMut<usize> for Matrix<W, T> {
    #[inline]
    fn index_mut(&mut self, y: usize) -> &mut Self::Output {
        &mut self.0[y]
    }
}

impl<const W: usize, T> Matrix<W, T> where T: Copy + ConstZero {
    #[inline]
    pub fn new() -> Self {
        Self(Vec::new())
    }

    #[inline]
    pub fn with_capacity(cap: usize) -> Self {
        Self(Vec::with_capacity(cap))
    }

    #[inline]
    pub fn new_filled(num_rows: usize) -> Self {
        Self(vec![[T::ZERO; W]; num_rows])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_index() {
        let m = Matrix::<5, i16>(vec![
            [1, 2, 3, 4, 5],
            [101, 102, 103, 104, 105],
            [201, 202, 203, 204, 205],
            [301, 302, 303, 304, 305],
        ]);

        assert_eq!(m[(1, 2)], 202);
        assert_eq!(m[(4, 0)], 5);
        assert_eq!(m[(2, 2)], 203);
        assert_eq!(m[(3, 0)], 4);
        assert_eq!(m[(3, 1)], 104);
        assert_eq!(m[(3, 2)], 204);
        assert_eq!(m[(3, 3)], 304);
    }

    #[test]
    fn matrix_gaussian_elimination() {
        let mut m = Matrix::<7, i16>(vec![
            [0, 0, 0, 0, 1, 1, 3],
            [0, 1, 0, 0, 0, 1, 5],
            [0, 0, 1, 1, 1, 0, 4],
            [1, 1, 0, 1, 0, 0, 7],
        ])
        .map(|v| v as f32);

        println!("input: {m:?}");

        m.gauss_jordan_elimination(1, |v| v.abs() < 0.001);

        assert_eq!(
            m.map(|v| v.round() as i16),
            Matrix::<7, i16>(vec![
                [1, 0, 0, 1, 0, -1, 2],
                [0, 1, 0, 0, 0, 1, 5],
                [0, 0, 1, 1, 0, -1, 1],
                [0, 0, 0, 0, 1, 1, 3],
            ])
        );
    }

    #[test]
    fn matrix_gaussian_elimination_wiki_example() {
        let mut m = Matrix::<4, i32>(vec![
            [2, 1, -1, 8],
            [-3, -1, 2, -11],
            [-2, 1, 2, -3],
        ]).map(|v| v as f32);

        println!("input: {m:?}");

        m.gauss_jordan_elimination(1, |v| v.abs() < 0.001);

        assert_eq!(
            m.map(|v| v.round() as i16),
            Matrix::<4, i16>(vec![
                [1, 0, 0, 2],
                [0, 1, 0, 3],
                [0, 0, 1, -1],
            ])
        );
    }

    #[test]
    fn matrix_swap_rows() {
        let mut m = Matrix::<8, i16>(vec![
            [0, 0, 0, 0, 0, 1, 1, 3],
            [0, 1, 0, 0, 0, 0, 1, 5],
            [0, 0, 0, 1, 1, 1, 0, 4],
            [1, 1, 0, 1, 0, 0, 0, 7],
        ]);

        m.swap_rows(0, 3);

        assert_eq!(
            m,
            Matrix::<8, i16>(vec![
                [1, 1, 0, 1, 0, 0, 0, 7],
                [0, 1, 0, 0, 0, 0, 1, 5],
                [0, 0, 0, 1, 1, 1, 0, 4],
                [0, 0, 0, 0, 0, 1, 1, 3],
            ])
        );
    }

    #[test]
    fn matrix_add_rows() {
        let mut m = Matrix::<8, i16>(vec![
            [0, 0, 0, 0, 0, 1, 1, 3],
            [0, 1, 0, 0, 0, 0, 1, 5],
            [0, 0, 0, 1, 1, 1, 0, 4],
            [1, 1, 0, 1, 0, 0, 0, 7],
        ]);

        m.add_row(0, 2, 15);

        assert_eq!(
            m,
            Matrix::<8, i16>(vec![
                [0, 0, 0, 15, 15, 16, 1, 63],
                [0, 1, 0, 0, 0, 0, 1, 5],
                [0, 0, 0, 1, 1, 1, 0, 4],
                [1, 1, 0, 1, 0, 0, 0, 7],
            ])
        );
    }
}
