use common::aoc::{BOTH_PARTS, Run};
use common::math::Matrix;
use common::parser::{Parsable, Parser};
use fxhash::FxHashMap;
use std::collections::hash_map::Entry;
use std::fmt::Debug;

pub fn main(r: &mut Run, input: &[u8]) {
    let instructions = r.run_parser::<ShovelLocationInstructions>(input).unwrap();

    r.run_part_alt(1, "Naive", || instructions.find_shovel_naive());
    r.run_part_alt(BOTH_PARTS, "Gauss", || {
        instructions.find_shovel_and_barrel()
    });

    r.add_info(
        "Instructions",
        instructions.data.iter().map(|i| i.len()).sum::<usize>(),
    );
    r.add_info("Variables", instructions.map.len());
}

struct ShovelLocationInstructions<'i> {
    map: FxHashMap<&'i [u8], usize>,
    data: Vec<Vec<Instruction>>,
}

impl<'i> ShovelLocationInstructions<'i> {
    fn find_shovel_naive(&self) -> String {
        let (x, y) = self.execute_instruction(self.map[b"SHOVEL".as_slice()]);
        format!("{x},{y}")
    }

    fn find_shovel_and_barrel(&self) -> String {
        let [(sx, sy), (bx, by)] = self.gauss_this_motherfucker([b"SHOVEL", b"X"]);
        format!("{sx},{sy}\n{bx},{by}")
    }

    fn gauss_this_motherfucker<const N: usize>(&self, keys: [&[u8]; N]) -> [(i32, i32); N] {
        const RHS_X: usize = 960 - 2;
        const RHS_Y: usize = 960 - 1;
        let variables = keys.map(|k| self.map[k]);
        let mut equation_matrix = Matrix::<960, f32>::with_capacity(960);

        for (index, instructions) in self.data.iter().enumerate() {
            for instruction in instructions.iter().copied() {
                match instruction {
                    Instruction::At(x, y) => {
                        equation_matrix.push_row([
                            (index, 1.0),
                            (RHS_X, x as f32),
                            (RHS_Y, y as f32),
                        ]);
                    }
                    Instruction::Between(a, b) => {
                        equation_matrix.push_row([(index, 2.0), (a, -1.0), (b, -1.0)]);
                    }
                    Instruction::From(from, x, y) => {
                        equation_matrix.push_row([
                            (index, 1.0),
                            (from, -1.0),
                            (RHS_X, x as f32),
                            (RHS_Y, y as f32),
                        ]);
                    }
                }
            }
        }

        equation_matrix.gauss_jordan_elimination(2, almost_zero);

        let mut res = [(-1, -1); N];
        for i in 0..equation_matrix.0.len() {
            for j in 0..N {
                let variable = variables[j];
                if !almost_zero(equation_matrix[i][variable]) {
                    res[j] = (
                        equation_matrix[i][RHS_X].round() as i32,
                        equation_matrix[i][RHS_Y].round() as i32,
                    );
                    break;
                }
            }
        }

        res
    }

    fn execute_instruction(&self, key: usize) -> (i32, i32) {
        match self.data[key][0] {
            Instruction::At(x, y) => (x, y),
            Instruction::Between(a, b) => {
                let (ax, ay) = self.execute_instruction(a);
                let (bx, by) = self.execute_instruction(b);
                ((ax + bx) / 2, (ay + by) / 2)
            }
            Instruction::From(other_index, x, y) => {
                let (ox, oy) = self.execute_instruction(other_index);
                (ox + x, oy + y)
            }
        }
    }

    fn ensure_instruction(&mut self, key: &'i [u8]) -> usize {
        match self.map.entry(key) {
            Entry::Occupied(e) => *e.get(),
            Entry::Vacant(e) => {
                let index = self.data.len();
                e.insert(index);
                self.data.push(Vec::new());

                index
            }
        }
    }

    fn add_instruction(&mut self, key: &'i [u8], instruction: Instruction) {
        let index = self.ensure_instruction(key);
        self.data[index].push(instruction);
    }

    fn new() -> Self {
        Self {
            map: FxHashMap::with_capacity_and_hasher(1024, Default::default()),
            data: Vec::with_capacity(1024),
        }
    }
}

impl<'i> Parsable<'i> for ShovelLocationInstructions<'i> {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut res = Self::new();

        while let Some(name) = input.word() {
            input.expect_bytes(b" is ")?;

            if input.expect_bytes(b"between ").is_some() {
                let a = res.ensure_instruction(input.word()?);
                input.expect_bytes(b" and ")?;
                let b = res.ensure_instruction(input.word()?);
                res.add_instruction(name, Instruction::Between(a, b));
            } else if input.expect_bytes(b"at ").is_some() {
                let x = input.signed_integer()?;
                input.expect_byte(b',')?;
                let y = input.signed_integer()?;
                res.add_instruction(name, Instruction::At(x, y))
            } else {
                let x = input.signed_integer()?;
                input.expect_byte(b',')?;
                let y = input.signed_integer()?;
                input.expect_bytes(b" from ")?;
                let from = res.ensure_instruction(input.word()?);
                res.add_instruction(name, Instruction::From(from, x, y));
            }

            input.expect_byte(b'\n')?;
        }

        Some(res)
    }
}

#[inline]
fn almost_zero(v: f32) -> bool {
    v.abs() < 1e-5
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Instruction {
    /// X is at 123,123
    At(i32, i32),
    /// X is between Y and Z
    Between(usize, usize),
    /// X is +16,-16 from Y
    From(usize, i32, i32),
}

#[cfg(test)]
mod tests {
    use super::*;

    const P1_EXAMPLE: &[u8] = b"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    const P2_SUBREDDIT_EXAMPLE_1: &[u8] = b"A is at 0,0
D is at 2,0
A is between B and C
D is between B and E
C is between D and E
";
    const P2_SUBREDDIT_EXAMPLE_2: &[u8] = b"A is at 0,0
A is between SHOVEL and X
SHOVEL is 10,10 from X
";

    const P2_SUBREDDIT_EXAMPLE_3: &[u8] = b"A is at 0,0
A is between B and F
C is +1,+1 from B
D is between C and E
E is +1,+1 from F
";

    const P2_SUBREDDIT_EXAMPLE_4: &[u8] = b"A is between NDSMC and B
A is at 0,0
B is at 5,0
";

    fn p(data: &[u8]) -> ShovelLocationInstructions<'_> {
        Parser::new(data).parse().unwrap()
    }

    #[test]
    fn part_1_naive_works_on_example() {
        assert_eq!(p(P1_EXAMPLE).find_shovel_naive(), "10185,13797".to_owned());
    }

    #[test]
    fn part_2_works_on_subreddit_examples() {
        assert_eq!(
            p(P2_SUBREDDIT_EXAMPLE_1).gauss_this_motherfucker([b"A", b"B", b"C", b"D", b"E"]),
            [(0, 0), (-6, 0), (6, 0), (2, 0), (10, 0),]
        );
        assert_eq!(
            p(P2_SUBREDDIT_EXAMPLE_2).gauss_this_motherfucker([b"X", b"SHOVEL"]),
            [(-5, -5), (5, 5)]
        );
        assert_eq!(
            p(P2_SUBREDDIT_EXAMPLE_3).gauss_this_motherfucker([b"D"]),
            [(1, 1)]
        );
        assert_eq!(
            p(P2_SUBREDDIT_EXAMPLE_4).gauss_this_motherfucker([b"NDSMC"]),
            [(-5, 0)]
        );
    }
}
