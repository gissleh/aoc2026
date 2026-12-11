use arrayvec::ArrayVec;
use common::aoc::Run;
use common::parser::{Parsable, Parser};
use common::sets::UnionFind;
use std::fmt::{Display, Formatter};
use std::ops::{BitAnd, BitOr, BitOrAssign, Not};

pub fn main(r: &mut Run, input: &[u8]) {
    let board = r
        .run_parser_alt::<SuperTraceGrid>("and most of P1", input)
        .unwrap();

    r.run_part(1, || board.print_time());
    r.run_part(2, || board.collapse_groups().print_time());

    r.add_info("Width", board.width);
    r.add_info("Height", board.height);
    r.add_info(
        "Unsolved",
        board.data.iter().filter(|v| v.0.count_ones() > 1).count(),
    );
}

#[derive(Copy, Clone, Eq, PartialEq, Default)]
struct Trace(u8);

impl Trace {
    #[inline]
    fn is_valid_on_board(&self) -> bool {
        self.0.count_ones() == 2
    }

    #[inline]
    fn print_time(&self) -> u64 {
        match *self {
            Self::VERTICAL => 2,
            Self::HORIZONTAL => 3,
            Self::DOWN_RIGHT => 5,
            Self::DOWN_LEFT => 7,
            Self::UP_RIGHT => 11,
            Self::UP_LEFT => 13,
            _ => unreachable!("{:b}", self.0),
        }
    }

    #[inline]
    fn next_pos(&self, i: usize, width: usize) -> Option<usize> {
        match *self {
            Self::UP => Some(i - width),
            Self::LEFT => Some(i - 1),
            Self::RIGHT => Some(i + 1),
            Self::DOWN => Some(i + width),
            _ => None,
        }
    }

    const OBSTRUCTION: Self = Trace(0b0000);
    const UP: Self = Trace(0b1000);
    const LEFT: Self = Trace(0b0100);
    const RIGHT: Self = Trace(0b0010);
    const DOWN: Self = Trace(0b0001);
    const VERTICAL: Self = Trace(Self::UP.0 | Self::DOWN.0);
    const HORIZONTAL: Self = Trace(Self::LEFT.0 | Self::RIGHT.0);
    const UP_LEFT: Self = Trace(Self::UP.0 | Self::LEFT.0);
    const UP_RIGHT: Self = Trace(Self::UP.0 | Self::RIGHT.0);
    const DOWN_LEFT: Self = Trace(Self::DOWN.0 | Self::LEFT.0);
    const DOWN_RIGHT: Self = Trace(Self::DOWN.0 | Self::RIGHT.0);
    const DAMAGED: Self = Trace(0b1111);
}

impl BitAnd for Trace {
    type Output = Self;

    #[inline]
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitOr for Trace {
    type Output = Self;

    #[inline]
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl Not for Trace {
    type Output = Self;

    #[inline]
    fn not(self) -> Self::Output {
        Self(!self.0 & 0b1111)
    }
}

impl BitOrAssign for Trace {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0
    }
}

impl Into<u8> for Trace {
    #[inline]
    fn into(self) -> u8 {
        match self {
            Self::OBSTRUCTION => b'#',
            Self::DAMAGED => b'.',
            Self::VERTICAL => b'|',
            Self::HORIZONTAL => b'-',
            Self::DOWN_RIGHT => b'F',
            Self::DOWN_LEFT => b'7',
            Self::UP_RIGHT => b'L',
            Self::UP_LEFT => b'J',
            _ => b'?',
        }
    }
}

impl From<u8> for Trace {
    #[inline]
    fn from(value: u8) -> Self {
        match value {
            b'#' => Self::OBSTRUCTION,
            b'.' => Self::DAMAGED,
            b'|' => Self::VERTICAL,
            b'-' => Self::HORIZONTAL,
            b'F' => Self::DOWN_RIGHT,
            b'7' => Self::DOWN_LEFT,
            b'L' => Self::UP_RIGHT,
            b'J' => Self::UP_LEFT,
            _ => unreachable!(),
        }
    }
}

#[derive(Clone)]
struct SuperTraceGrid {
    data: Vec<SuperTrace>,
    width: usize,
    height: usize,
}

impl Display for SuperTraceGrid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                let i = self.pos(x, y);
                if let Some(trace) = self.data[i].try_get() {
                    let ch: u8 = trace.into();
                    write!(f, "{}", ch as char)?;
                } else if self.data[i] == SuperTrace::OBSTRUCTION {
                    write!(f, "#")?;
                } else {
                    write!(f, "{}", self.data[i].0.count_ones())?;
                }
            }

            writeln!(f)?;
        }

        Ok(())
    }
}

impl SuperTraceGrid {
    fn collapse_trace(&mut self, x: usize, y: usize, trace: Trace) {
        let i = self.pos(x, y);
        let v = self.data[i].collapse(trace);
        self.data[i] = v;
        self.propagate(v, i, x, y);
    }

    fn collapse_edges(&mut self) {
        let corners = [
            (0, 0, Trace::DOWN_RIGHT),
            (self.width - 1, 0, Trace::DOWN_LEFT),
            (0, self.height - 1, Trace::UP_RIGHT),
            (self.width - 1, self.height - 1, Trace::UP_LEFT),
        ];
        for (cx, cy, trace) in corners {
            let ci = self.pos(cx, cy);
            if self.data[ci] != SuperTrace::OBSTRUCTION {
                self.collapse_trace(cx, cy, trace);
            }
        }

        let top_edge = SuperTrace::ANY_TRACE.propagate_obstruction(Trace::UP);
        let bottom_edge = SuperTrace::ANY_TRACE.propagate_obstruction(Trace::DOWN);
        let left_edge = SuperTrace::ANY_TRACE.propagate_obstruction(Trace::LEFT);
        let right_edge = SuperTrace::ANY_TRACE.propagate_obstruction(Trace::RIGHT);
        let last_row_offset = self.width * (self.height - 1);
        for x in 1..self.width - 1 {
            self.data[x] = self.data[x] & top_edge;
            self.propagate(self.data[x], x, x, 0);
            self.data[last_row_offset + x] = self.data[last_row_offset + x] & bottom_edge;
            self.propagate(
                self.data[last_row_offset + x],
                last_row_offset + x,
                x,
                self.height - 1,
            );
        }
        for y in 1..self.height - 1 {
            let o = self.width * y;
            self.data[o] = self.data[o] & left_edge;
            self.propagate(self.data[o], o, 0, y);
            let o2 = o + self.width - 1;
            self.data[o2] = self.data[o2] & right_edge;
            self.propagate(self.data[o2], o2, self.width - 1, y);
        }
    }

    fn collapse_groups(&self) -> Self {
        const GROUP_CHECK_DIRS: [Trace; 4] = [Trace::UP, Trace::LEFT, Trace::RIGHT, Trace::DOWN];

        let mut res = self.clone();
        let mut union_find = UnionFind::new(res.data.len());

        loop {
            let mut found_any = false;

            for i in 0..res.data.len() {
                let curr = res.data[i];
                if let Some(trace) = curr.try_get() {
                    for dir in GROUP_CHECK_DIRS {
                        if trace & dir == Trace::OBSTRUCTION {
                            continue;
                        }

                        let j = dir.next_pos(i, self.width).unwrap();
                        union_find.union(i, j);
                    }
                }
            }
            union_find.flatten();

            for i in 0..self.data.len() {
                let curr = res.data[i];

                if curr.0.count_ones() == 1 {
                    continue;
                }

                if res.propagate_groups(&union_find, i, i % self.width, i / self.width) {
                    found_any = true;
                }
            }

            if !found_any {
                break;
            }
        }

        res
    }

    fn propagate(&mut self, value: SuperTrace, pos: usize, x: usize, y: usize) {
        for (ni, nx, ny, dir_to_current, dir_to_neighbor) in self.neighbors(pos, x, y) {
            let next = self.data[ni].propagate_neighbor(value, dir_to_current, dir_to_neighbor);
            if next != self.data[ni] {
                self.data[ni] = next;
                self.propagate(next, ni, nx, ny);
            }
        }
    }

    fn propagate_groups(&mut self, union_find: &UnionFind, pos: usize, x: usize, y: usize) -> bool {
        let mut anything_changed = false;
        let cg = union_find.find(pos);
        for (ni, nx, ny, dir_to_current, _) in self.neighbors(pos, x, y) {
            if self.data[ni].0.count_ones() == 1 {
                continue;
            }

            let ng = union_find.find(ni);
            if ng == cg {
                let next = self.data[ni].propagate_obstruction(dir_to_current);
                if next != self.data[ni] {
                    self.data[ni] = next;
                    self.propagate(next, ni, nx, ny);
                    anything_changed = true;
                }
            }
        }

        anything_changed
    }

    #[inline]
    fn neighbors(
        &self,
        pos: usize,
        x: usize,
        y: usize,
    ) -> ArrayVec<(usize, usize, usize, Trace, Trace), 4> {
        let mut checks = ArrayVec::<(usize, usize, usize, Trace, Trace), 4>::new();
        if x > 0 {
            checks.push((pos - 1, x - 1, y, Trace::RIGHT, Trace::LEFT));
        }
        if y > 0 {
            checks.push((pos - self.width, x, y - 1, Trace::DOWN, Trace::UP));
        }
        if x < self.width - 1 {
            checks.push((pos + 1, x + 1, y, Trace::LEFT, Trace::RIGHT));
        }
        if y < self.height - 1 {
            checks.push((pos + self.width, x, y + 1, Trace::UP, Trace::DOWN));
        }
        checks
    }

    fn print_time(&self) -> u64 {
        let mut sum = 0;
        let mut x = 0u64;
        let mut y = 0u64;
        let w = self.width as u64;

        for o in 0..self.data.len() {
            let trace = self.data[o].value();
            if trace.is_valid_on_board() {
                let fac = x * 1000 + y + 1;
                sum += fac * trace.print_time();
            }

            x += 1;
            if x == w {
                x = 0;
                y += 1;
            }
        }

        sum
    }

    #[inline]
    fn pos(&self, x: usize, y: usize) -> usize {
        (y * self.width) + x
    }

    #[inline]
    fn new(width: usize, height: usize) -> Self {
        Self {
            data: vec![SuperTrace::ANY_TRACE; width * height],
            width,
            height,
        }
    }
}

impl<'i> Parsable<'i> for SuperTraceGrid {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let width = input.clone().line()?.len();
        let height = input.len() / (width + 1);

        let mut res = Self::new(width, height);

        let mut i = 0;
        for _ in 0..height {
            let line = input.line()?;
            for x in 0..line.len() {
                if line[x] != b'.' {
                    res.data[i] = res.data[i].collapse(Trace::from(line[x]));
                }

                i += 1;
            }
        }

        for y in 0..height {
            for x in 0..width {
                let i = res.pos(x, y);
                res.propagate(res.data[i], i, x, y);
            }
        }
        res.collapse_edges();

        Some(res)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct SuperTrace(u8);

impl SuperTrace {
    const OBSTRUCTION: Self = Self(0);
    const ANY_TRACE: Self = Self(0b0011_1111);

    const OPTIONS: [Trace; 6] = [
        Trace::HORIZONTAL,
        Trace::VERTICAL,
        Trace::UP_LEFT,
        Trace::UP_RIGHT,
        Trace::DOWN_LEFT,
        Trace::DOWN_RIGHT,
    ];
    const BITS: [u8; 6] = [1 << 0, 1 << 1, 1 << 2, 1 << 3, 1 << 4, 1 << 5];

    #[inline]
    const fn value(self) -> Trace {
        match self.0 {
            0 => Trace::OBSTRUCTION,
            1 => Trace::HORIZONTAL,
            2 => Trace::VERTICAL,
            4 => Trace::UP_LEFT,
            8 => Trace::UP_RIGHT,
            16 => Trace::DOWN_LEFT,
            32 => Trace::DOWN_RIGHT,
            _ => Trace::DAMAGED,
        }
    }

    #[inline]
    fn try_get(self) -> Option<Trace> {
        if self.0.count_ones() == 1 {
            Some(Self::OPTIONS[self.0.trailing_zeros() as usize])
        } else {
            None
        }
    }

    #[inline]
    #[allow(dead_code)]
    const fn from_trace(trace: Trace) -> Self {
        Self(Self::BITS[Self::trace_index(trace)])
    }

    #[inline]
    #[allow(dead_code)]
    fn from_traces(traces: &[Trace]) -> Self {
        Self(
            traces
                .iter()
                .map(|t| Self::trace_index(*t))
                .fold(0u8, |acc, i| acc | Self::BITS[i]),
        )
    }

    #[inline]
    const fn collapse(self, trace: Trace) -> Self {
        if trace.0 == Trace::OBSTRUCTION.0 {
            Self(0)
        } else {
            let bit = Self::BITS[Self::trace_index(trace)];
            Self(bit)
        }
    }

    #[inline]
    fn propagate_obstruction(self, dir_to_obstruction: Trace) -> Self {
        let mut res = self;
        for i in 0..6 {
            if self.0 & Self::BITS[i] == 0 {
                // I can't lose a possibility I don't have
                continue;
            }
            let opt_i = Self::OPTIONS[i];
            if opt_i & dir_to_obstruction == dir_to_obstruction {
                res.0 &= !Self::BITS[i];
            }
        }

        res
    }

    #[inline]
    fn propagate_neighbor(
        self,
        neighbor: SuperTrace,
        dir_to_neighbor: Trace,
        dir_from_neighbor: Trace,
    ) -> Self {
        if neighbor == Self::OBSTRUCTION {
            return self.propagate_obstruction(dir_to_neighbor);
        }

        let mut res = self;
        for i in 0..6 {
            if self.0 & Self::BITS[i] == 0 {
                // I can't lose a possibility I don't have
                continue;
            }
            let opt_i = Self::OPTIONS[i];

            let mut found = false;
            for j in 0..6 {
                if neighbor.0 & Self::BITS[j] == 0 {
                    continue;
                }
                let opt_j = Self::OPTIONS[j];

                let connects_neighbor = opt_i & dir_to_neighbor == dir_to_neighbor;
                let connects_self = opt_j & dir_from_neighbor == dir_from_neighbor;
                if connects_neighbor == connects_self {
                    found = true;
                    break;
                }
            }

            if !found {
                res.0 &= !Self::BITS[i];
            }
        }

        res
    }

    #[inline]
    const fn trace_index(trace: Trace) -> usize {
        match trace {
            Trace::HORIZONTAL => 0,
            Trace::VERTICAL => 1,
            Trace::UP_LEFT => 2,
            Trace::UP_RIGHT => 3,
            Trace::DOWN_LEFT => 4,
            Trace::DOWN_RIGHT => 5,
            _ => unreachable!(),
        }
    }
}

impl BitAnd for SuperTrace {
    type Output = Self;

    #[inline]
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P1_EXAMPLE_1: &[u8] = b"...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
    const P1_EXAMPLE_2: &[u8] = b"..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n";
    const P2_EXAMPLE_1: &[u8] = b"F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n";
    const P1_EXAMPLE_TINY: &[u8] = b"F-7\n|#|\nL-J\n";

    #[test]
    fn trace_possibilities_collapse() {
        assert_eq!(
            SuperTrace::ANY_TRACE.propagate_obstruction(Trace::RIGHT),
            SuperTrace::from_traces(&[Trace::UP_LEFT, Trace::VERTICAL, Trace::DOWN_LEFT])
        );

        assert_eq!(
            SuperTrace::ANY_TRACE
                .propagate_obstruction(Trace::LEFT)
                .propagate_obstruction(Trace::UP),
            SuperTrace::from_trace(Trace::DOWN_RIGHT)
        );

        assert_eq!(
            SuperTrace::ANY_TRACE.propagate_neighbor(
                SuperTrace::from_trace(Trace::HORIZONTAL),
                Trace::LEFT,
                Trace::RIGHT
            ),
            SuperTrace::from_traces(&[Trace::UP_LEFT, Trace::HORIZONTAL, Trace::DOWN_LEFT])
        );
    }

    #[test]
    fn part_1_works_on_example_1() {
        let board = SuperTraceGrid::parse(&mut Parser::new(P1_EXAMPLE_1)).unwrap();
        println!("after:\n{}", board);

        assert_eq!(board.print_time(), 290521);
    }

    #[test]
    fn part_1_works_on_example_2() {
        let board = SuperTraceGrid::parse(&mut Parser::new(P1_EXAMPLE_2)).unwrap();
        println!("after:\n{}", board);

        assert_eq!(board.print_time(), 1853455);
    }

    #[test]
    fn part_2_works_on_example_1() {
        let board = SuperTraceGrid::parse(&mut Parser::new(P2_EXAMPLE_1)).unwrap();
        println!("before:\n{}", board);
        let completed_board = board.collapse_groups();
        println!("after:\n{}", completed_board);

        assert_eq!(completed_board.print_time(), 662985);
    }

    // --- SuperTraceGrid: one test per suspected bug ---

    #[test]
    fn super_trace_is_connectable_with_non_connecting_neighbor() {
        assert_eq!(
            SuperTrace::ANY_TRACE.propagate_neighbor(
                SuperTrace::from_trace(Trace::VERTICAL),
                Trace::LEFT,
                Trace::RIGHT
            ),
            SuperTrace::from_traces(&[Trace::VERTICAL, Trace::UP_RIGHT, Trace::DOWN_RIGHT])
        );
    }

    #[test]
    fn super_trace_is_connectable_with_undecided_neighbor() {
        assert_eq!(
            SuperTrace::ANY_TRACE.propagate_neighbor(
                SuperTrace::ANY_TRACE,
                Trace::LEFT,
                Trace::RIGHT
            ),
            SuperTrace::ANY_TRACE
        );
    }

    #[test]
    fn super_trace_is_collapse_propagates_in_all_four_directions() {
        // No edge constraints: only the centre | should affect its four neighbours.
        let mut grid = SuperTraceGrid::new(3, 3);
        grid.collapse_trace(1, 1, Trace::VERTICAL);
        let at = |g: &SuperTraceGrid, x, y| g.data[g.pos(x, y)];

        assert_eq!(
            at(&grid, 1, 0),
            SuperTrace::from_traces(&[Trace::VERTICAL, Trace::DOWN_LEFT, Trace::DOWN_RIGHT]),
            "above"
        );
        assert_eq!(
            at(&grid, 0, 1),
            SuperTrace::from_traces(&[Trace::VERTICAL, Trace::UP_LEFT, Trace::DOWN_LEFT]),
            "left"
        );
        assert_eq!(
            at(&grid, 2, 1),
            SuperTrace::from_traces(&[Trace::VERTICAL, Trace::UP_RIGHT, Trace::DOWN_RIGHT]),
            "right"
        );
        assert_eq!(
            at(&grid, 1, 2),
            SuperTrace::from_traces(&[Trace::VERTICAL, Trace::UP_LEFT, Trace::UP_RIGHT]),
            "below"
        );
    }

    #[test]
    fn super_trace_grid_parse_accepts_obstructions() {
        SuperTraceGrid::parse(&mut Parser::new(P1_EXAMPLE_TINY)).unwrap();
    }

    #[test]
    fn super_trace_grid_print_time_works_on_tiny_example() {
        let grid = SuperTraceGrid::parse(&mut Parser::new(P1_EXAMPLE_TINY)).unwrap();
        assert_eq!(grid.print_time(), 50104);
    }

    #[test]
    fn super_trace_grid_edges_constrain_left_column() {
        let grid =
            SuperTraceGrid::parse(&mut Parser::new(b".....\n.....\n.....\n.....\n")).unwrap();
        assert_eq!(
            grid.data[grid.pos(0, 1)],
            SuperTrace::from_traces(&[Trace::VERTICAL, Trace::UP_RIGHT])
        );
    }

    #[test]
    fn super_trace_grid_large_empty_board_does_not_blow_the_stack() {
        let n = 300;
        let mut input = Vec::new();
        for _ in 0..n {
            input.extend(std::iter::repeat_n(b'.', n));
            input.push(b'\n');
        }
        let grid = SuperTraceGrid::parse(&mut Parser::new(&input)).unwrap();
        assert!(
            grid.data.iter().all(|t| *t != SuperTrace::OBSTRUCTION),
            "a '.' cell was wiped to zero options"
        );
    }
}
