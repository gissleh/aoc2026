use common::aoc::Run;
use common::parser::{Parsable, Parser};
use common::search::dijkstra::Dijkstra;
use common::search::{SearchOrder, SearchSpace};
use fxhash::FxHashMap;
use std::fmt::{Display, Formatter};

pub fn main(r: &mut Run, data: &[u8]) {
    let map = r.run_parser::<AmphipodMap<2>>(data).unwrap();
    r.run_part(1, || map.cost_to_organize().unwrap());
    let unfolded_map = r.run_modify(|| map.unfold());
    r.run_part(2, || unfolded_map.cost_to_organize().unwrap());

    r.add_info("Map (P1)", map);
    r.add_info("Map (P2)", unfolded_map);
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct AmphipodMap<const N: usize> {
    hallway: [u8; 11],
    rooms: [[u8; N]; 4],
}

impl<const N: usize> AmphipodMap<N> {
    const COMPLETED_MAP: Self = Self {
        hallway: [0; 11],
        rooms: [[1; N], [2; N], [3; N], [4; N]],
    };

    #[inline]
    fn topmost_amphipod(&self, r: usize) -> Option<usize> {
        for i in 0..N {
            if self.rooms[r][i] != 0 {
                return Some(i);
            }
        }

        None
    }

    fn cost_to_organize(&self) -> Option<u32> {
        let mut search = Dijkstra::with_capacity(64);
        let mut seen = FxHashMap::with_capacity_and_hasher(64, Default::default());

        search.push((*self, 0u32));
        seen.mark_seen((*self, 0u32));

        while let Some((map, cost)) = search.pop() {
            if map == Self::COMPLETED_MAP {
                return Some(cost);
            }

            for r in 0..4 {
                if map.rooms[r] == [(r + 1) as u8; N] {
                    continue;
                }

                if let Some(i) = map.topmost_amphipod(r) {
                    for h in NON_ROOM_POSITIONS {
                        if map.hallway[h] != 0 {
                            continue;
                        }

                        if let Some((next, move_cost)) = map.move_out(r, i, h) {
                            let next_cost = cost + move_cost;
                            if seen.mark_seen((next, next_cost)) {
                                search.push((next, next_cost));
                            }
                        }
                    }
                }
            }

            for h in NON_ROOM_POSITIONS {
                if map.hallway[h] == 0 {
                    continue;
                }

                if let Some((next, move_cost)) = map.move_home(h) {
                    let next_cost = cost + move_cost;
                    if seen.mark_seen((next, next_cost)) {
                        search.push((next, next_cost));
                    }
                }
            }
        }

        None
    }

    fn move_out(&self, r: usize, i: usize, h: usize) -> Option<(Self, u32)> {
        let just_outside = ROOM_POSITIONS[r];
        let check_range = if h < just_outside {
            h..=just_outside
        } else {
            just_outside..=h
        };
        for x in check_range {
            if self.hallway[x] != 0 {
                return None;
            }
        }

        let energy_level = ENERGY_LEVELS[self.rooms[r][i] as usize];

        let mut next = *self;
        next.hallway[h] = self.rooms[r][i];
        next.rooms[r][i] = 0;

        Some((
            next,
            (energy_level * (i + 1 + just_outside.abs_diff(h))) as u32,
        ))
    }

    /// move_home returns a new board if the amphipod at `h` can move home. It'll stop if the
    /// home contains at least one neighbor.
    fn move_home(&self, h: usize) -> Option<(Self, u32)> {
        let r = (self.hallway[h] - 1) as usize;
        if self.rooms[r]
            .iter()
            .find(|v| **v != 0 && **v != self.hallway[h])
            .is_some()
        {
            return None;
        }

        let just_outside = ROOM_POSITIONS[r];
        let check_range = if h < just_outside {
            h + 1..=just_outside
        } else {
            just_outside..=h - 1
        };
        for x in check_range {
            if self.hallway[x] != 0 {
                return None;
            }
        }

        let i = self.rooms[r].iter().position(|a| *a != 0).unwrap_or(N) - 1;

        let energy_level = ENERGY_LEVELS[self.hallway[h] as usize];

        let mut next = *self;
        next.rooms[r][i] = next.hallway[h];
        next.hallway[h] = 0;

        Some((
            next,
            (energy_level * (i + 1 + just_outside.abs_diff(h))) as u32,
        ))
    }
}

impl AmphipodMap<2> {
    #[inline]
    fn unfold(&self) -> AmphipodMap<4> {
        AmphipodMap::<4> {
            hallway: self.hallway,
            rooms: [
                [self.rooms[0][0], 4, 4, self.rooms[0][1]],
                [self.rooms[1][0], 3, 2, self.rooms[1][1]],
                [self.rooms[2][0], 2, 1, self.rooms[2][1]],
                [self.rooms[3][0], 1, 3, self.rooms[3][1]],
            ],
        }
    }
}

impl<'i> Parsable<'i> for AmphipodMap<2> {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut rooms = [[0u8; 2]; 4];

        input.expect_bytes(b"#############\n#...........#\n###")?;
        for i in 0..4 {
            rooms[i][0] = 1 + input.uppercase_letter()? - b'A';
            input.expect_byte(b'#')?;
        }
        input.expect_bytes(b"##\n  #")?;
        for i in 0..4 {
            rooms[i][1] = 1 + input.uppercase_letter()? - b'A';
            input.expect_byte(b'#')?;
        }
        input.expect_bytes(b"\n  #########\n")?;

        Some(Self {
            hallway: [0; 11],
            rooms,
        })
    }
}

impl<const N: usize> Display for AmphipodMap<N> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "#############")?;
        write!(f, "#")?;
        for i in 0..11 {
            if self.hallway[i] != 0 {
                write!(f, "{}", (self.hallway[i] - 1 + b'A') as char)?;
            } else {
                write!(f, ".")?;
            }
        }
        writeln!(f, "#")?;
        write!(f, "###")?;
        for r in 0..4 {
            if self.rooms[r][0] != 0 {
                write!(f, "{}", (self.rooms[r][0] - 1 + b'A') as char)?;
            } else {
                write!(f, ".")?;
            }
            write!(f, "#")?;
        }
        writeln!(f, "##")?;

        for i in 1..N {
            write!(f, "  #")?;
            for r in 0..4 {
                if self.rooms[r][i] != 0 {
                    write!(f, "{}", (self.rooms[r][i] - 1 + b'A') as char)?;
                } else {
                    write!(f, ".")?;
                }
                write!(f, "#")?;
            }
            writeln!(f, "")?;
        }

        writeln!(f, "  #########")
    }
}

const ROOM_POSITIONS: [usize; 4] = [2, 4, 6, 8];
const NON_ROOM_POSITIONS: [usize; 7] = [0, 1, 3, 5, 7, 9, 10];
const ENERGY_LEVELS: [usize; 5] = [0, 1, 10, 100, 1000];
