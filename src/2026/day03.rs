use common::aoc::Run;
use common::grid::{Grid, VecGrid};
use common::parser::{Parsable, Parser};
use std::cmp::min;

pub fn main(r: &mut Run, input: &[u8]) {
    let forest = r.run_parser::<Forest>(input).unwrap();

    let square_count = r.run_part(1, || forest.count_squares());
    r.run_part(2, || square_count + forest.count_rotated_squares());
}

struct Forest {
    grid: VecGrid<u32, u8>,
}

impl Forest {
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
                    let y2 = y + oy;
                    for ox in 1..width - x {
                        let x2 = x + ox;
                        if self.grid[(x2, y2)] != TREE {
                            continue;
                        }
                        if x < oy || y2 + ox >= height {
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

                        // oy = 1, ox = 3
                        // .#...
                        // ....#
                        // .....
                        // #....
                        // ...#.
                    }
                }
            }
        }

        count
    }
}

impl<'i> Parsable<'i> for Forest {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let width = input.clone().line()?.len();
        let height = input.len() / (width + 1);
        let width = width as u32;
        let height = height as u32;
        let mut grid = VecGrid::new((width, height));

        for y in 0..height {
            let line = input.line()?;
            grid.row_mut(y).copy_from_slice(line);
        }

        Some(Self { grid })
    }
}

const TREE: u8 = b'#';

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_MAP_1_1: &[u8] = b"#...#\n.....\n.....\n.....\n#...#\n";
    const EXAMPLE_MAP_1_2: &[u8] = b".#...\n....#\n.....\n#....\n...#.\n";
    const EXAMPLE_MAP_1_3: &[u8] = b"..#..\n.....\n#...#\n.....\n..#..\n";

    const EXAMPLE_MAP_FULL: &[u8] = b"#######\n#######\n#######\n#######\n#######\n#######\n#######\n";

    fn p(data: &[u8]) -> Forest {
        Parser::new(data).parse().unwrap()
    }

    #[test]
    fn part_2_works_on_examples() {
        assert_eq!(p(EXAMPLE_MAP_1_1).count_rotated_squares(), 0);
        assert_eq!(p(EXAMPLE_MAP_1_2).count_rotated_squares(), 1);
        assert_eq!(p(EXAMPLE_MAP_1_3).count_rotated_squares(), 1);
        assert_eq!(p(EXAMPLE_MAP_FULL).count_squares() + p(EXAMPLE_MAP_FULL).count_rotated_squares(), 196);
    }
}
