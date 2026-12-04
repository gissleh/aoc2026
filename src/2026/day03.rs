use common::aoc::Run;
use common::grid::{Grid, RawGrid};
use common::parser::{Parsable, Parser};
use fxhash::FxHashSet;
use std::cmp::min;

pub fn main(r: &mut Run, input: &[u8]) {
    let forest = r.run_parser::<Forest>(input).unwrap();

    let square_count = r.run_part(1, || forest.count_squares());
    r.run_part(2, || square_count + forest.count_rotated_squares());

    r.add_info_debug("Size", forest.grid.size());
    r.add_info("Trees", input.iter().filter(|c| **c == TREE).count());

    let forest_hs = r.run_parser_alt::<ForestHS>("HS", input).unwrap();
    let square_count_hs = r.run_part_alt(1, "HS", || forest_hs.count_squares());
    r.run_part_alt(2, "HS", || {
        square_count_hs + forest_hs.count_rotated_squares()
    });

    r.add_info("Trees (HS)", forest_hs.trees.len());
}

struct Forest<'i> {
    grid: RawGrid<'i, u32>,
}

impl<'i> Forest<'i> {
    fn count_squares(&self) -> u32 {
        let mut count = 0;
        let (width, height) = self.grid.size();

        for y in 0..height {
            for x in 0..width {
                if self.grid[(x, y)] == TREE {
                    for o in 1..min(width - x, height - y) {
                        let x2 = x + o;
                        let y2 = y + o;

                        if self.grid[(x2, y)] == TREE
                            && self.grid[(x, y2)] == TREE
                            && self.grid[(x2, y2)] == TREE
                        {
                            count += 1;
                        }
                    }
                }
            }
        }

        count
    }

    fn count_rotated_squares(&self) -> u32 {
        let mut count = 0;
        let (width, height) = self.grid.size();

        for y in 0..height {
            for x in 0..width {
                if self.grid[(x, y)] != TREE {
                    continue;
                }

                for oy in 1..height - y {
                    if x < oy {
                        continue;
                    }

                    let y2 = y + oy;
                    for ox in 1..width - x {
                        // oy = 1, ox = 3
                        // .1...
                        // ....2
                        // .....
                        // 3....
                        // ...4.

                        let x2 = x + ox;
                        if self.grid[(x2, y2)] != TREE {
                            continue;
                        }
                        if y2 + ox >= height {
                            continue;
                        }
                        let (x3, y3) = (x - oy, y + ox);
                        if self.grid[(x3, y3)] != TREE {
                            continue;
                        }
                        let (x4, y4) = (x2 - oy, y2 + ox);
                        if self.grid[(x4, y4)] != TREE {
                            continue;
                        }

                        count += 1;
                    }
                }
            }
        }

        count
    }
}

impl<'i> Parsable<'i> for Forest<'i> {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self {
            grid: RawGrid::new(input.everything()?)?,
        })
    }
}

struct ForestHS {
    trees: FxHashSet<(i32, i32)>,
    width: i32,
    height: i32,
}

impl ForestHS {
    fn count_squares(&self) -> u32 {
        let mut count = 0;

        for (x, y) in self.trees.iter().copied() {
            for o in 1..min(self.width - x, self.height - y) {
                let x2 = x + o;
                let y2 = y + o;

                if self.trees.contains(&(x2, y))
                    && self.trees.contains(&(x, y2))
                    && self.trees.contains(&(x2, y2))
                {
                    count += 1;
                }
            }
        }

        count
    }

    fn count_rotated_squares(&self) -> u32 {
        let mut count = 0;

        for (x, y) in self.trees.iter().copied() {
            for (x2, y2) in self.trees.iter().copied() {
                if x2 <= x || y2 <= y {
                    continue;
                }

                let ox = x2 - x;
                let oy = y2 - y;

                if !self.trees.contains(&(x - oy, y + ox)) {
                    continue;
                }
                if !self.trees.contains(&(x2 - oy, y2 + ox)) {
                    continue;
                }

                count += 1;
            }
        }

        count
    }
}

impl<'i> Parsable<'i> for ForestHS {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut trees = FxHashSet::with_capacity_and_hasher(2048, Default::default());
        let mut width = 0;
        let mut y = 0i32;
        while let Some(line) = input.line() {
            width = line.len() as i32;
            for i in 0..line.len() {
                if line[i] == TREE {
                    trees.insert((i as i32, y));
                }
            }

            y += 1;
        }

        Some(Self {
            trees,
            width,
            height: y,
        })
    }
}

const TREE: u8 = b'#';

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_MAP_1_1: &[u8] = b"#...#\n.....\n.....\n.....\n#...#\n";
    const EXAMPLE_MAP_1_2: &[u8] = b".#...\n....#\n.....\n#....\n...#.\n";
    const EXAMPLE_MAP_1_3: &[u8] = b"..#..\n.....\n#...#\n.....\n..#..\n";

    const EXAMPLE_MAP_FULL: &[u8] =
        b"#######\n#######\n#######\n#######\n#######\n#######\n#######\n";

    fn p(data: &[u8]) -> Forest<'_> {
        Parser::new(data).parse().unwrap()
    }

    #[test]
    fn part_2_works_on_examples() {
        assert_eq!(p(EXAMPLE_MAP_1_1).count_rotated_squares(), 0);
        assert_eq!(p(EXAMPLE_MAP_1_2).count_rotated_squares(), 1);
        assert_eq!(p(EXAMPLE_MAP_1_3).count_rotated_squares(), 1);
        assert_eq!(
            p(EXAMPLE_MAP_FULL).count_squares() + p(EXAMPLE_MAP_FULL).count_rotated_squares(),
            196
        );
    }
}
