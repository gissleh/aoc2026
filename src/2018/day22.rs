use common::aoc::Run;
use common::geo::ManhattanDistance;
use common::grid::{Grid, VecGrid};
use common::parser::{Parsable, Parser};
use common::search::dijkstra::DialsAlgorithm;
use common::search::{CH, SearchOrder};
use std::mem;

pub fn main(r: &mut Run, data: &[u8]) {
    let cave_map = r.run_parser_alt::<CaveMap>("and build grid", data).unwrap();

    r.run_part(1, || cave_map.risk_level());
    r.run_part(2, || cave_map.shortest_path());

    r.add_info_debug("Position", cave_map.target);
}

const TORCH: u8 = 1;
const MAGIC_NUMBER: u32 = 20183;

struct CaveMap {
    grid: VecGrid<u16, u8>,
    target: (u16, u16),
}

impl<'i> Parsable<'i> for CaveMap {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self::new(input.parse()?))
    }
}

impl CaveMap {
    #[inline]
    fn risk_level(&self) -> u16 {
        let row_index = self.target.0 as usize;

        (0..=self.target.1)
            .flat_map(|y| self.grid.row(y)[..=row_index].iter().copied())
            .map(|v| v as u16)
            .sum()
    }

    fn shortest_path(&self) -> u16 {
        let mut next_moves = Vec::with_capacity(4);
        let mut search =
            DialsAlgorithm::with_capacity(128)
                .with_space(vec![CH(u16::MAX, 0); (self.grid.size().0 as usize) << 12]);

        search.push((
            pack_key(0, 0, TORCH),
            CH(0, (0, 0).manhattan_distance(&self.target)),
        ));

        while let Some((key, CH(time, _))) = search.pop() {
            let (x, y, equipped_tool) = split_key(key);

            if (x, y) == self.target {
                if equipped_tool == TORCH {
                    return time;
                } else {
                    search.push((pack_key(x, y, TORCH), CH(time + 7, 0)));
                    continue;
                }
            }

            if x > 0 {
                next_moves.push((x - 1, y, self.grid[(x - 1, y)]));
            }
            if y > 0 {
                next_moves.push((x, y - 1, self.grid[(x, y - 1)]));
            }
            next_moves.push((x + 1, y, self.grid[(x + 1, y)]));
            next_moves.push((x, y + 1, self.grid[(x, y + 1)]));

            let current_terrain = self.grid[(x, y)];
            let other_tool = 3 - current_terrain - equipped_tool;

            for (next_x, next_y, next_erosion_level) in next_moves.drain(..) {
                let heuristic = (next_x, next_y).manhattan_distance(&self.target);
                if equipped_tool != (next_erosion_level % 3) as u8 {
                    search.push((
                        pack_key(next_x, next_y, equipped_tool),
                        CH(time + 1, heuristic),
                    ));
                } else {
                    search.push((
                        pack_key(next_x, next_y, other_tool),
                        CH(time + 8, heuristic),
                    ));
                }
            }
        }

        0
    }

    fn new(target: Target) -> Self {
        let mut prev = &mut [0u16; 160];
        let mut curr = &mut [0u16; 160];
        let mut grid = VecGrid::new((160, target.pos.1 + 16));

        prev[0] = (target.depth % MAGIC_NUMBER) as u16;
        for i in 1..160usize {
            let x = i as u32;
            prev[i] = (((x * 16807) + target.depth) % MAGIC_NUMBER) as u16
        }
        for (cell, erosion_level) in grid.row_mut(0).iter_mut().zip(prev.iter()) {
            *cell = (*erosion_level % 3) as u8;
        }

        for y in 1..(target.pos.1 + 16) {
            curr[0] = (((y as u32 * 48271) + target.depth) % MAGIC_NUMBER) as u16;
            for i in 1..160usize {
                curr[i] =
                    (((curr[i - 1] as u32 * prev[i] as u32) + target.depth) % MAGIC_NUMBER) as u16
            }
            for (cell, erosion_level) in grid.row_mut(y).iter_mut().zip(curr.iter()) {
                *cell = (*erosion_level % 3) as u8;
            }

            mem::swap(&mut curr, &mut prev)
        }

        grid[target.pos] = ((target.depth % MAGIC_NUMBER) % 3) as u8;

        Self {
            grid,
            target: target.pos,
        }
    }
}

#[inline]
fn pack_key(x: u16, y: u16, tool: u8) -> u32 {
    let mut key = (x as u32) << 12;
    key |= (y as u32) << 2;
    key |= tool as u32;

    key
}

#[inline]
fn split_key(key: u32) -> (u16, u16, u8) {
    let tool = (key & 0b11) as u8;
    let y = ((key >> 2) & 0b1111111111) as u16;
    let x = (key >> 12) as u16;

    (x, y, tool)
}

struct Target {
    depth: u32,
    pos: (u16, u16),
}

impl<'i> Parsable<'i> for Target {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        input.expect_bytes(b"depth: ")?;
        let depth = input.unsigned_integer()?;
        input.expect_bytes(b"\ntarget: ")?;
        let x = input.unsigned_integer()?;
        input.expect_byte(b',')?;
        let y = input.unsigned_integer()?;
        input.expect_byte(b'\n')?;
        Some(Self { depth, pos: (x, y) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_TARGET: Target = Target {
        depth: 510,
        pos: (10, 10),
    };

    #[test]
    fn part_1_works_on_example() {
        assert_eq!(CaveMap::new(EXAMPLE_TARGET).risk_level(), 114)
    }

    #[test]
    fn part_2_works_on_example() {
        assert_eq!(CaveMap::new(EXAMPLE_TARGET).shortest_path(), 45)
    }

    #[test]
    fn key_packing() {
        const TEST_KEYS: &'static [(u16, u16, u8)] = &[(123, 234, 1), (383, 129, 0), (997, 884, 2)];

        for key in TEST_KEYS {
            assert_eq!(split_key(pack_key(key.0, key.1, key.2)), *key);
        }
    }
}
