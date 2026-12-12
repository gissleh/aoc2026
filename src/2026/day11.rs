use common::aoc::Run;
use common::parser::{Parsable, Parser};
use std::fmt::{Debug, Display, Formatter};
use std::mem;

pub fn main(r: &mut Run, input: &[u8]) {
    let program: Program = r.run_parser(input).unwrap();

    r.run_part(1, || program.run(2026));
    r.run_part(2, || {
        program
            .run_rev_ranges(2026)
            .iter()
            .map(|v| v.len())
            .sum::<i64>()
    });

    r.add_info("Instructions", program.instructions.len());
}

struct Program {
    instructions: Vec<Instruction>,
}

impl Program {
    #[inline]
    fn run(&self, acc: i64) -> i64 {
        self.instructions.iter().fold(acc, |acc, i| i.run(acc))
    }

    #[inline]
    #[allow(dead_code)]
    fn run_rev(&self, initial: i64) -> Vec<i64> {
        let mut current = Vec::with_capacity(self.instructions.len() * 2);
        let mut next = Vec::with_capacity(self.instructions.len() * 2);

        current.push(initial);

        for instruction in self.instructions.iter().rev() {
            for acc in current.drain(0..) {
                let (left, right) = instruction.run_reverse(acc);
                if let Some(left) = left {
                    next.push(left);
                }
                if let Some(right) = right {
                    next.push(right);
                }
            }

            next.sort_unstable();
            next.dedup();

            #[cfg(test)]
            println!("{:?} ({})", next, next.len());

            mem::swap(&mut current, &mut next);
        }

        current
    }

    #[inline]
    fn run_rev_ranges(&self, res: i64) -> Vec<Range> {
        let mut current = Vec::with_capacity(self.instructions.len() * 2);
        let mut next = Vec::with_capacity(self.instructions.len() * 2);

        current.push(Range::new(res));

        for instruction in self.instructions.iter().rev() {
            for acc in current.drain(0..) {
                let (left, right) = instruction.run_reverse_range(acc);
                if left != Range::NONE {
                    next.push(left);
                }
                if right != Range::NONE {
                    next.push(right);
                }
            }

            Range::compress_vec(&mut next);

            #[cfg(test)]
            println!(
                "{:?} ({}/{:?})",
                next,
                next.len(),
                next.iter().map(|v| v.len()).sum::<i64>()
            );

            mem::swap(&mut current, &mut next);
        }

        current
    }
}

impl<'i> Parsable<'i> for Program {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut instructions = Vec::with_capacity(128);
        while let Some(instruction) = input.parse() {
            instructions.push(instruction);
            input.expect_byte(b'\n')?;
        }

        Some(Self { instructions })
    }
}

struct Instruction {
    operation: Operation,
    condition: Condition,
}

impl Instruction {
    #[inline]
    const fn run(&self, acc: i64) -> i64 {
        if self.condition.check(acc) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    #[inline]
    fn run_reverse(&self, value: i64) -> (Option<i64>, Option<i64>) {
        let value_rev = self.operation.revert(value);
        if self.condition.check(value_rev) {
            if self.condition.check(value) {
                (Some(value_rev), None)
            } else {
                (Some(value_rev), Some(value))
            }
        } else {
            if self.condition.check(value) {
                (None, None)
            } else {
                (Some(value), None)
            }
        }
    }

    #[inline]
    fn run_reverse_range(&self, range: Range) -> (Range, Range) {
        let range_rev = self.operation.revert_range(range);
        let (rev_passes, _) = self.condition.check_range(range_rev);
        let (_, obv_fails) = self.condition.check_range(range);
        (rev_passes, obv_fails)
    }
}

impl<'i> Parsable<'i> for Instruction {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let operation: Operation;
        let condition: Condition;

        input.expect_bytes(b"acc = ")?;
        if input.expect_bytes(b"acc + ").is_some() {
            let n = input.signed_integer()?;
            operation = Operation::AccAddN(n);
        } else {
            let n = input.signed_integer()?;
            input.expect_bytes(b" - acc")?;
            operation = Operation::NSubAcc(n);
        }

        if input.expect_bytes(b" if acc ").is_some() {
            if input.expect_bytes(b"> ").is_some() {
                condition = Condition::AccGreaterThan(input.signed_integer()?);
            } else {
                input.expect_bytes(b"< ")?;
                condition = Condition::AccLessThan(input.signed_integer()?);
            }
        } else {
            condition = Condition::None;
        }

        Some(Self {
            operation,
            condition,
        })
    }
}

enum Operation {
    NSubAcc(i64),
    AccAddN(i64),
}

impl Operation {
    #[inline]
    const fn apply(&self, acc: i64) -> i64 {
        match self {
            Self::NSubAcc(n) => *n - acc,
            Self::AccAddN(n) => acc + *n,
        }
    }

    #[inline]
    const fn revert(&self, acc: i64) -> i64 {
        match self {
            Self::NSubAcc(n) => *n - acc,
            Self::AccAddN(n) => acc - *n,
        }
    }

    #[inline]
    const fn revert_range(&self, Range(a, b): Range) -> Range {
        match self {
            Self::NSubAcc(n) => Range(*n - (b - 1), (*n - a) + 1),
            Self::AccAddN(n) => Range(a - *n, b - *n),
        }
    }
}

enum Condition {
    None,
    AccGreaterThan(i64),
    AccLessThan(i64),
}

impl Condition {
    #[inline]
    const fn check(&self, acc: i64) -> bool {
        match self {
            Self::None => true,
            Self::AccGreaterThan(value) => acc > *value,
            Self::AccLessThan(value) => acc < *value,
        }
    }

    /// Check returns how much of the range passes the check
    #[inline]
    const fn check_range(&self, range: Range) -> (Range, Range) {
        let (passes, fails) = match *self {
            Self::None => (range, Range::NONE),
            Self::AccGreaterThan(value) => {
                if value >= range.1 - 1 {
                    (Range::NONE, range)
                } else if range.0 > value {
                    (range, Range::NONE)
                } else {
                    (Range(value + 1, range.1), Range(range.0, value + 1))
                }
            }
            Self::AccLessThan(value) => {
                if range.1 - 1 < value {
                    (range, Range::NONE)
                } else if range.0 >= value {
                    (Range::NONE, range)
                } else {
                    (Range(range.0, value), Range(value, range.1))
                }
            }
        };

        (passes, fails)
    }
}

#[derive(Ord, PartialOrd, Eq, PartialEq, Copy, Clone)]
struct Range(i64, i64);

impl Range {
    const NONE: Self = Self(0, 0);

    #[inline]
    const fn len(&self) -> i64 {
        self.1 - self.0
    }

    #[inline]
    fn try_merge_right(&self, rhs: Self) -> Option<Self> {
        if self.1 >= rhs.0 {
            Some(Self(self.0, rhs.1))
        } else {
            None
        }
    }

    #[inline]
    fn compress_vec(vec: &mut Vec<Self>) {
        let new_len = Self::compress(vec.as_mut_slice());
        vec.truncate(new_len);
    }

    fn compress(arr: &mut [Self]) -> usize {
        arr.sort_unstable();
        let mut i = 0;
        for j in 1..arr.len() {
            if let Some(merged) = arr[i].try_merge_right(arr[j]) {
                arr[i] = merged;
            } else {
                i += 1;
                arr[i] = arr[j];
            }
        }

        i + 1
    }

    fn new(value: i64) -> Self {
        Self(value, value + 1)
    }
}

impl Debug for Range {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

impl Display for Range {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if *self != Self::NONE {
            write!(f, "{}-{}", self.0, self.1)
        } else {
            write!(f, "<none>")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_works_on_example() {
        assert_eq!(Program::parse_raw(P1_EXAMPLE).unwrap().run(2026), 3545,)
    }

    #[test]
    fn part_2_naive_works_on_example() {
        assert_eq!(
            Program::parse_raw(P1_EXAMPLE).unwrap().run_rev(2026),
            [
                412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449,
                450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489,
                490, 495, 496, 497, 498, 503, 504, 507,
            ],
        )
    }

    #[test]
    fn part_2_with_ranges_works_on_example() {
        assert_eq!(
            Program::parse_raw(P1_EXAMPLE).unwrap().run_rev_ranges(2026),
            [
                Range(412, 413),
                Range(415, 417),
                Range(421, 425),
                Range(429, 431),
                Range(433, 434),
                Range(438, 439),
                Range(441, 443),
                Range(447, 451),
                Range(455, 457),
                Range(459, 461),
                Range(463, 465),
                Range(469, 473),
                Range(477, 479),
                Range(481, 482),
                Range(486, 487),
                Range(489, 491),
                Range(495, 499),
                Range(503, 505),
                Range(507, 508),
            ],
        )
    }

    #[test]
    fn range_conditions_edge_cases() {
        assert_eq!(
            Condition::AccGreaterThan(1554).check_range(Range(1553, 1555)),
            (Range::NONE, Range(1553, 1555))
        );
        assert_eq!(
            Condition::AccGreaterThan(1554).check_range(Range(1555, 1561)),
            (Range(1555, 1561), Range::NONE)
        );
        assert_eq!(
            Condition::AccLessThan(1000).check_range(Range(1000, 1005)),
            (Range::NONE, Range(1000, 1005))
        );
        assert_eq!(
            Condition::AccLessThan(1000).check_range(Range(995, 1000)),
            (Range(995, 1000), Range::NONE)
        );
        assert_eq!(
            Condition::AccGreaterThan(1000).check_range(Range(995, 1005)),
            (Range(1001, 1005), Range(995, 1001))
        );
        assert_eq!(
            Condition::AccLessThan(1000).check_range(Range(995, 1005)),
            (Range(995, 1000), Range(1000, 1005))
        );
        assert_eq!(
            Condition::AccGreaterThan(995).check_range(Range(995, 1005)),
            (Range(996, 1005), Range(995, 996))
        );
    }

    #[test]
    fn ranges_merge_correctly() {
        assert_eq!(
            Range(0, 16).try_merge_right(Range(16, 32)),
            Some(Range(0, 32))
        );
        assert_eq!(
            Range(0, 16).try_merge_right(Range(0, 32)),
            Some(Range(0, 32))
        );
        assert_eq!(
            Range(0, 32).try_merge_right(Range(29, 472)),
            Some(Range(0, 472))
        );
        assert_eq!(Range(0, 32).try_merge_right(Range(55, 472)), None);
        assert_eq!(Range(0, 32).try_merge_right(Range(33, 64)), None);
    }

    const P1_EXAMPLE: &[u8] = b"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";
}
