use arrayvec::ArrayVec;
use common::aoc::Run;
use common::grid::{Grid, RawGrid, VecGrid};
use common::parser::{Parsable, Parser};
use common::search::bfs::BFS;
use common::search::dijkstra::Dijkstra;
use common::search::{CH, SearchOrder};
use fxhash::{FxHashMap, FxHashSet};
use rayon::prelude::*;
use std::collections::hash_map::Entry;

pub fn main(r: &mut Run, input: &[u8]) {
    let maps = r.run_parser::<Maps<'_>>(input).unwrap();

    r.run_part(1, || maps.minimal_individual_steps());
    r.run_part(2, || maps.minimal_broadcast_steps());
}

struct Maps<'i> {
    maps: Vec<Map<'i>>,
}

impl<'i> Maps<'i> {
    fn minimal_individual_steps(&self) -> u64 {
        self.maps
            .iter()
            .map(|m| m.minimal_steps_to_shelters() as u64)
            .product()
    }

    fn minimal_broadcast_steps(&self) -> u64 {
        self.maps
            .par_iter()
            .map(|m| m.minimal_broadcast_steps_to_shelters() as u64)
            .product()
    }
}

impl<'i> Parsable<'i> for Maps<'i> {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut maps = Vec::new();
        while let Some(map) = input.parse::<Map<'i>>() {
            maps.push(map);
        }

        if maps.len() > 0 {
            Some(Self { maps })
        } else {
            None
        }
    }
}

struct Map<'i> {
    grid: RawGrid<'i, u8>,
    robots: ArrayVec<(u8, u8), 16>,
    shelters: ArrayVec<(u8, u8), 16>,
}

impl<'i> Map<'i> {
    fn minimal_steps_to_shelters(&self) -> u32 {
        let mut search = BFS::new();
        let mut seen = FxHashSet::<(u8, u8)>::default();

        let mut res = 0;
        for (rx, ry) in self.robots.iter().copied() {
            seen.clear();
            seen.insert((rx, ry));
            search.reset_order();
            search.push((rx, ry, 0));

            'search_loop: while let Some((x, y, steps)) = search.pop() {
                for (nx, ny) in [(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)] {
                    match self.grid[(nx, ny)] {
                        SHELTER => {
                            res += steps + 1;
                            break 'search_loop;
                        }
                        WALL => {}
                        FLOOR | ROBOT => {
                            if seen.insert((nx, ny)) {
                                search.push((nx, ny, steps + 1));
                            }
                        }

                        _ => unreachable!(),
                    }
                }
            }
        }

        res
    }

    fn build_reverse_grid(&self) -> VecGrid<u8, u8> {
        let mut search = BFS::new();
        let mut res = VecGrid::new_filled(self.grid.size(), u8::MAX);

        for (sx, sy) in self.shelters.iter().copied() {
            search.push((sx, sy, 0u8));
            res[(sx, sy)] = 0;
        }

        while let Some((x, y, steps)) = search.pop() {
            for (nx, ny) in [(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)] {
                match self.grid[(nx, ny)] {
                    WALL | SHELTER => {}
                    FLOOR | ROBOT => {
                        if res[(nx, ny)] == u8::MAX {
                            res[(nx, ny)] = steps;
                            search.push((nx, ny, steps + 1));
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }

        res
    }

    fn minimal_broadcast_steps_to_shelters(&self) -> u32 {
        let mut search = Dijkstra::new();
        let mut seen = FxHashMap::<ArrayVec<(u8, u8), 16>, u16>::default();
        let rev_grid = self.build_reverse_grid();

        seen.insert(self.robots.clone(), 0);
        search.push((self.robots.clone(), CH(0, u16::MAX)));

        while let Some((robots, CH(steps, _))) = search.pop() {
            for dir in [
                Direction::Up,
                Direction::Left,
                Direction::Right,
                Direction::Down,
            ] {
                let mut sheltered = 0;
                let mut next_robots = robots.clone();
                for i in 0..robots.len() {
                    let (nx, ny) = dir.next(robots[i]);
                    match self.grid[(nx, ny)] {
                        SHELTER => {
                            sheltered += 1;
                            next_robots[i] = (nx, ny)
                        }
                        WALL => {
                            if self.grid[robots[i]] == SHELTER {
                                sheltered += 1
                            }
                        }
                        FLOOR | ROBOT => next_robots[i] = (nx, ny),
                        _ => unreachable!(),
                    }
                }

                if sheltered == robots.len() {
                    return steps as u32 + 1;
                }

                let heuristic = next_robots.iter().map(|r| rev_grid[*r]).max().unwrap() as u16;
                let c = steps + 1;
                let ch = CH(c, heuristic);

                match seen.entry(next_robots.clone()) {
                    Entry::Occupied(mut e) => {
                        if c < *e.get() {
                            *e.get_mut() = c;
                            search.push((next_robots, ch));
                        }
                    }
                    Entry::Vacant(e) => {
                        e.insert(c);
                        search.push((next_robots, ch));
                    }
                }
            }
        }

        panic!("too bad")
    }
}

#[derive(Debug)]
enum Direction {
    Up,
    Left,
    Down,
    Right,
}

impl Direction {
    #[inline]
    fn next(&self, (x, y): (u8, u8)) -> (u8, u8) {
        match self {
            Self::Up => (x, y - 1),
            Self::Left => (x - 1, y),
            Self::Right => (x + 1, y),
            Self::Down => (x, y + 1),
        }
    }
}

impl<'i> Parsable<'i> for Map<'i> {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let width = input.clone().line()?.len();
        let paragraph = input.paragraph()?;
        let grid = RawGrid::new(paragraph)?;
        let mut robots = ArrayVec::new();
        let mut shelters = ArrayVec::new();
        let shelter_y = grid.size().1 - 2;
        for x in 0..width as u8 {
            if grid[(x, 1)] == ROBOT {
                robots.push((x, 1));
            }

            if grid[(x, shelter_y)] == SHELTER {
                shelters.push((x, shelter_y));
            }
        }

        assert_eq!(shelters.len(), robots.len());

        Some(Self {
            grid,
            robots,
            shelters,
        })
    }
}

const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';
const WALL: u8 = b'#';
const FLOOR: u8 = b'.';

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_works_on_example() {
        let maps = Parser::new(P1_EXAMPLE).parse::<Maps>().unwrap();
        assert_eq!(maps.minimal_individual_steps(), 48384)
    }

    #[test]
    fn p2_works_on_example() {
        let maps = Parser::new(P1_EXAMPLE).parse::<Maps>().unwrap();
        assert_eq!(maps.maps[1].minimal_broadcast_steps_to_shelters(), 16);
        assert_eq!(maps.maps[2].minimal_broadcast_steps_to_shelters(), 34);
    }

    const P1_EXAMPLE: &[u8] = b"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";
}
