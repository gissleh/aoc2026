use common::aoc::Run;
use common::grid::{Grid, RawGrid};
use common::parser::{Parsable, Parser};
use common::search::bfs::BFS;
use common::search::dijkstra::Dijkstra;
use common::search::{SearchOrder, SearchSpace};
use fxhash::FxHashMap;
use num_traits::AsPrimitive;

pub fn main(r: &mut Run, input: &[u8]) {
    let schematic: Schematic = r.run_parser(input).unwrap();

    r.run_part(1, || schematic.workshop_at_10());

    r.add_info("Rooms", schematic.rooms.len());
    r.add_info("Mundane Width", schematic.room_size.0);
    r.add_info("Mundane Height", schematic.room_size.1);
    r.add_info_debug(
        "Mundane Paths",
        schematic
            .mundane_paths()
            .iter()
            .map(|v| v.iter().flatten().filter(|v| **v > 0).count())
            .sum::<usize>(),
    );
    r.add_info_debug(
        "Level 1 Paths",
        schematic
            .level_1_paths(&schematic.mundane_paths())
            .iter()
            .map(|v| v.valid_paths().count())
            .sum::<usize>(),
    );
    r.add_info_debug(
        "Level 2 Paths",
        schematic
            .level_n_paths(&schematic.level_1_paths(&schematic.mundane_paths()))
            .iter()
            .map(|v| v.valid_paths().count())
            .sum::<usize>(),
    );
}

struct Schematic<'i> {
    rooms: Vec<Room<'i>>,
    lookup_map: [u8; 256],
    room_size: (u8, u8),
    edge_positions: [Vec<(u8, u8)>; 4],
}

impl<'i> Schematic<'i> {
    fn workshop_at_10(&self) -> u64 {
        let mundane_paths = self.mundane_paths();
        let mut current = self.level_1_paths(&mundane_paths);
        for _ in 0..8 {
            current = self.level_n_paths(&current);
        }

        current[self.room_index(b'T')]
            .shortest_left_right_crossing()
            .unwrap()
    }

    fn level_n_paths(&self, lower_level: &[RecursivePaths]) -> Vec<RecursivePaths> {
        // steps by edge index, by src index
        let (rw, rh) = self.room_size;
        let mut res = vec![RecursivePaths::new(rw); self.rooms.len()];

        let mut search = Dijkstra::with_capacity(2048);
        let mut seen = FxHashMap::default();

        for (i, room) in self.rooms.iter().enumerate() {
            for (src_dir, positions) in self.edge_positions.iter().enumerate() {
                let src_dir = src_dir as u8;
                for (src_edge, (sx, sy)) in positions.iter().copied().enumerate() {
                    let src_edge = src_edge as u8;

                    search.reset_order();
                    for se in 0..rw {
                        search.push(((sx, sy, se, src_dir), 0u64));
                    }
                    seen.reset_space();

                    while let Some(((x, y, se, dir), step)) = search.pop() {
                        if !seen.mark_seen(((x, y, se, dir), step)) {
                            continue;
                        }

                        let neighbor_positions = [
                            (0u8, y == 0, (x, y.wrapping_sub(1))),
                            (1u8, x == 0, (x.wrapping_sub(1), y)),
                            (2u8, x == rw - 1, (x + 1, y)),
                            (3u8, y == rh - 1, (x, y + 1)),
                        ];

                        let room_from = self.room_index(room.recursive_map[(x, y)]);
                        for (dst_dir, exits, (nx, ny)) in neighbor_positions {
                            if dir == dst_dir {
                                continue;
                            }

                            let costs = lower_level[room_from].costs(se, dir, dst_dir);

                            if exits {
                                let min_cost = costs.iter().filter(|c| **c > 0).min();

                                if let Some(min_cost) = min_cost {
                                    let dst_edge = if dst_dir == 1 || dst_dir == 2 { y } else { x };

                                    res[i].mark(
                                        src_edge,
                                        src_dir,
                                        dst_edge,
                                        dst_dir,
                                        (step + *min_cost) as u64,
                                    );
                                }
                            } else {
                                let next_src_dir = opposite_dir(dst_dir);
                                for (dst_edge, cost) in costs.iter().copied().enumerate() {
                                    if cost == 0 {
                                        continue;
                                    }

                                    search.push((
                                        (nx, ny, dst_edge as u8, next_src_dir),
                                        step + cost,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        res
    }

    fn level_1_paths(&self, mundanes: &[[[u8; 4]; 4]]) -> Vec<RecursivePaths> {
        // steps by edge index, by src index
        let (rw, rh) = self.room_size;
        let mut res = vec![RecursivePaths::new(rw); self.rooms.len()];

        let mut search = Dijkstra::with_capacity(2048);
        let mut seen = TinySeenGrid::new();

        for (i, room) in self.rooms.iter().enumerate() {
            for (src_dir, positions) in self.edge_positions.iter().enumerate() {
                let src_dir = src_dir as u8;
                for (src_edge, (sx, sy)) in positions.iter().copied().enumerate() {
                    let src_edge = src_edge as u8;

                    search.reset_order();
                    search.push(((sx, sy, src_dir), 0u32));
                    seen.reset_space();

                    while let Some(((x, y, dir), step)) = search.pop() {
                        if !seen.mark_seen((x, y)) {
                            continue;
                        }

                        let neighbor_positions = [
                            (0u8, y == 0, (x, y.wrapping_sub(1))),
                            (1u8, x == 0, (x.wrapping_sub(1), y)),
                            (2u8, x == rw - 1, (x + 1, y)),
                            (3u8, y == rh - 1, (x, y + 1)),
                        ];

                        let room_from = self.room_index(room.recursive_map[(x, y)]);
                        for (dst_dir, exits, (nx, ny)) in neighbor_positions {
                            if dir == dst_dir {
                                continue;
                            }

                            let cost = mundanes[room_from][dir as usize][dst_dir as usize] as u32;
                            if cost == 0 {
                                continue;
                            }

                            if exits {
                                let dst_edge = if dst_dir == 1 || dst_dir == 2 { y } else { x };

                                res[i].mark(
                                    src_edge,
                                    src_dir,
                                    dst_edge,
                                    dst_dir,
                                    (step + cost) as u64,
                                );
                            } else {
                                search.push(((nx, ny, opposite_dir(dst_dir)), step + cost));
                            }
                        }
                    }
                }
            }
        }

        res
    }

    fn mundane_paths(&self) -> Vec<[[u8; 4]; 4]> {
        let mut res = vec![[[0u8; 4]; 4]; self.rooms.len()];
        let mut search = BFS::with_capacity(2048);
        let mut seen = TinySeenGrid::new();
        let (rw, rh) = self.room_size;
        let (rcx, rcy) = (rw / 2, rh / 2);
        let exits = [(rcx, 0), (0, rcy), (rw - 1, rcy), (rcx, rh - 1)];

        for (i, room) in self.rooms.iter().enumerate() {
            for (j, exit) in exits.iter().enumerate() {
                seen.reset_space();
                seen.mark_seen(*exit);
                search.reset_order();
                search.push((*exit, 0u8));

                while let Some(((x, y), steps)) = search.pop() {
                    for (_, next) in Self::neighbor_positions(x, y, self.room_size) {
                        if room.mundane_map[next] == b'.' {
                            if seen.mark_seen(next) {
                                if let Some(dst) = exits.iter().position(|p| *p == next) {
                                    res[i][j][dst] = steps + 2;
                                    res[i][dst][j] = steps + 2;
                                } else {
                                    search.push((next, steps + 1));
                                }
                            }
                        }
                    }
                }
            }
        }

        res
    }

    #[inline]
    fn room_index(&self, name: u8) -> usize {
        self.lookup_map[name as usize] as usize
    }

    fn neighbor_positions(x: u8, y: u8, rs: (u8, u8)) -> impl Iterator<Item = (usize, (u8, u8))> {
        [
            (0usize, y > 0, (x, y.wrapping_sub(1))),
            (1usize, x > 0, (x.wrapping_sub(1), y)),
            (2usize, x < rs.0 - 1, (x + 1, y)),
            (3usize, y < rs.1 - 1, (x, y + 1)),
        ]
        .into_iter()
        .filter(|(_, c, _)| *c)
        .map(|(i, _, p)| (i, p))
    }
}

impl<'i> Parsable<'i> for Schematic<'i> {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut res = Self {
            lookup_map: [u8::MAX; 256],
            rooms: Vec::with_capacity(64),
            room_size: (0, 0),
            edge_positions: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
        };

        while input.expect_bytes(b"Room \"").is_some() {
            let name = input.byte()?;
            input.expect_bytes(b"\":\n\n")?;
            res.lookup_map[name as usize] = res.rooms.len() as u8;
            res.rooms.push(input.parse()?);
            input.expect_bytes(b"\n");
        }

        res.room_size = res.rooms.get(0)?.mundane_map.size();
        res.edge_positions = generate_edge_positions(res.room_size);

        Some(res)
    }
}

struct Room<'i> {
    recursive_map: RawGrid<'i, u8>,
    mundane_map: RawGrid<'i, u8>,
}

impl<'i> Parsable<'i> for Room<'i> {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let recursive_map = RawGrid::new(input.paragraph()?)?;
        let mundane_map = RawGrid::new(input.paragraph()?)?;

        Some(Self {
            recursive_map,
            mundane_map,
        })
    }
}

pub struct TinySeenGrid([u32; 32]);

impl TinySeenGrid {
    #[inline]
    pub const fn new() -> Self {
        Self([0u32; 32])
    }
}

impl SearchSpace<(u8, u8)> for TinySeenGrid {
    #[inline]
    fn reset_space(&mut self) {
        self.0.fill(0);
    }

    #[inline]
    fn is_seen(&self, (x, y): &(u8, u8)) -> bool {
        let i = AsPrimitive::<usize>::as_(*y);
        let b = 1u32 << AsPrimitive::<u32>::as_(*x);

        self.0[i] & b == b
    }

    #[inline]
    fn mark_seen(&mut self, (x, y): (u8, u8)) -> bool {
        let i = AsPrimitive::<usize>::as_(y);
        let b = 1u32 << AsPrimitive::<u32>::as_(x);

        if self.0[i] & b == 0 {
            self.0[i] |= b;
            true
        } else {
            false
        }
    }
}

#[inline]
const fn opposite_dir(dir: u8) -> u8 {
    //  0
    // 1 2
    //  3
    3 - dir
}

fn generate_edge_positions((rw, rh): (u8, u8)) -> [Vec<(u8, u8)>; 4] {
    let rx = rw - 1;
    let by = rh - 1;

    [
        (0..rw).map(|x| (x, 0)).collect(),
        (0..rh).map(|y| (0, y)).collect(),
        (0..rh).map(|y| (rx, y)).collect(),
        (0..rw).map(|x| (x, by)).collect(),
    ]
}

#[derive(Clone, Debug)]
struct RecursivePaths {
    data: [Vec<[Vec<u64>; 4]>; 4],
}

impl RecursivePaths {
    #[inline]
    fn costs(&self, src_edge: u8, src_dir: u8, dst_dir: u8) -> &[u64] {
        &self.data[src_dir as usize][src_edge as usize][dst_dir as usize]
    }

    #[inline]
    fn mark(&mut self, src_edge: u8, src_dir: u8, dst_edge: u8, dst_dir: u8, cost: u64) {
        let existing = &mut self.data[src_dir as usize][src_edge as usize][dst_dir as usize]
            [dst_edge as usize];
        if *existing == 0 || *existing > cost {
            *existing = cost
        }
    }

    #[inline]
    fn shortest_left_right_crossing(&self) -> Option<u64> {
        self.data[1]
            .iter()
            .filter_map(|from_src_edge| from_src_edge[2].iter().filter(|v| **v > 0).min().copied())
            .min()
            .map(|v| v - 1)
    }

    fn valid_paths(&self) -> impl Iterator<Item = (u8, u8, u8, u8, u64)> {
        self.data
            .iter()
            .enumerate()
            .map(|(src_dir, list)| {
                list.iter()
                    .enumerate()
                    .map(move |(src_edge, list)| {
                        list.iter()
                            .enumerate()
                            .map(move |(dst_dir, list)| {
                                list.iter()
                                    .copied()
                                    .enumerate()
                                    .filter(|(_, cost)| *cost > 0)
                                    .map(move |(dst_edge, cost)| {
                                        (
                                            src_dir as u8,
                                            src_edge as u8,
                                            dst_dir as u8,
                                            dst_edge as u8,
                                            cost,
                                        )
                                    })
                            })
                            .flatten()
                    })
                    .flatten()
            })
            .flatten()
    }

    #[inline]
    fn new(rw: u8) -> Self {
        let rw = rw as usize;
        Self {
            data: [
                Self::empty_part(rw),
                Self::empty_part(rw),
                Self::empty_part(rw),
                Self::empty_part(rw),
            ],
        }
    }

    fn empty_part(rw: usize) -> Vec<[Vec<u64>; 4]> {
        vec![[vec![0; rw], vec![0; rw], vec![0; rw], vec![0; rw]]; rw]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mundane_paths_are_appropriately_mundane() {
        assert_eq!(
            Schematic::parse_raw(EXAMPLE).unwrap().mundane_paths(),
            vec![
                [[0, 9, 5, 7], [9, 0, 7, 5], [5, 7, 0, 5], [7, 5, 5, 0]],
                [[0, 0, 5, 0], [0, 0, 0, 5], [5, 0, 0, 0], [0, 5, 0, 0]],
                [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
                [[0, 5, 0, 0], [5, 0, 0, 0], [0, 0, 0, 5], [0, 0, 5, 0]],
            ]
        );
    }

    #[test]
    fn level1_left_right_works_in_example() {
        // My code calculates the steps to end up past it, the final should be -1
        let s = Schematic::parse_raw(EXAMPLE).unwrap();
        assert_eq!(
            s.level_1_paths(&s.mundane_paths())[0].shortest_left_right_crossing(),
            Some(40)
        );
    }

    #[test]
    fn part_1_works_on_example() {
        // My code calculates the steps to end up past it, the final should be -1
        let s = Schematic::parse_raw(EXAMPLE).unwrap();
        assert_eq!(s.workshop_at_10(), 19472200);
    }

    const EXAMPLE: &[u8] = b"Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";
}
