use common::aoc::Run;
use common::parser::{Parsable, Parser};
use fxhash::FxHashSet;
use std::cmp::min;

pub fn main(r: &mut Run, data: &[u8]) {
    let (points, folds) = r.run_parse(data, parse).unwrap();

    r.run_part(1, || part_1(&points, folds[0]));
    r.run_part(2, || part_2(&points, &folds));

    r.add_info("Points", points.len());
    r.add_info_debug("Folds", folds);
}

fn part_1(points: &[(u16, u16)], fold: Fold) -> usize {
    points
        .iter()
        .map(|p| fold.apply(*p))
        .collect::<FxHashSet<_>>()
        .len()
}

fn part_2(points: &[(u16, u16)], folds: &[Fold]) -> String {
    let (w, h) = folds.iter().fold(points[0], |(min_x, min_y), f| match f {
        Fold::X(x) => (min(*x - 1, min_x), min_y),
        Fold::Y(y) => (min_x, min(*y, min_y)),
    });
    let w = w as usize;
    let h = h as usize;

    let mut grid = points
        .iter()
        .map(|p| folds.iter().fold(*p, |p, f| f.apply(p)))
        .fold(vec![b' '; (w + 1) * h], |mut grid, (x, y)| {
            grid[y as usize * (w + 1) + x as usize] = b'#';
            grid
        });
    for i in 1..=h {
        grid[(i * (w + 1)) - 1] = b'\n';
    }

    String::from_utf8_lossy_owned(grid)
}

fn parse(mut input: Parser) -> Option<(Vec<(u16, u16)>, Vec<Fold>)> {
    let mut points = Vec::with_capacity(128);
    let mut folds = Vec::with_capacity(64);

    while let Some(x) = input.unsigned_integer() {
        input.expect_byte(b',')?;
        let y = input.unsigned_integer()?;
        input.expect_byte(b'\n')?;
        points.push((x, y));
    }

    input.expect_byte(b'\n')?;

    while let Some(fold) = input.parse() {
        folds.push(fold);
        input.expect_byte(b'\n')?;
    }

    Some((points, folds))
}

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum Fold {
    X(u16),
    Y(u16),
}

impl Fold {
    #[inline]
    fn apply(&self, (x, y): (u16, u16)) -> (u16, u16) {
        match self {
            Fold::X(fx) if x > *fx => (x - (x - fx) * 2, y),
            Fold::Y(fy) if y > *fy => (x, y - (y - fy) * 2),
            _ => (x, y),
        }
    }
}

impl<'i> Parsable<'i> for Fold {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        input.expect_bytes(b"fold along ")?;
        let coord = input.byte()?;
        input.expect_byte(b'=')?;
        let value = input.unsigned_integer()?;

        match coord {
            b'x' => Some(Self::X(value)),
            b'y' => Some(Self::Y(value)),
            _ => None,
        }
    }
}
