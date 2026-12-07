use std::collections::hash_map::Entry;
use std::fmt::Debug;
use fxhash::FxHashMap;
use common::aoc::Run;
use common::math::Matrix;
use common::parser::{Parsable, Parser};

pub fn main(r: &mut Run, input: &[u8]) {
    let instructions = r.run_parser::<ShovelLocationInstructions>(input).unwrap();

    r.run_part_alt(1, "Naive", || instructions.find_shovel_naive());
    r.run_part_alt(1, "Gauss", || instructions.find_shovel());
    r.run_part_alt(2, "Gauss", || instructions.find_barrel());

    r.add_info("Instructions", instructions.data.iter().map(|i| i.len()).sum::<usize>());
    r.add_info("Variables", instructions.map.len());
}

struct ShovelLocationInstructions<'i> {
    map: FxHashMap<&'i [u8], usize>,
    data: Vec<Vec<Instruction>>,
}

impl<'i> ShovelLocationInstructions<'i> {
    fn find_shovel(&self) -> String {
        let (x, y) = self.gauss_this_motherfucker(b"SHOVEL".as_slice());
        format!("{x},{y}")
    }

    fn find_shovel_naive(&self) -> String {
        let (x, y) = self.execute_instruction(self.map[b"SHOVEL".as_slice()]);
        format!("{x},{y}")
    }

    fn find_barrel(&self) -> String {
        let (x, y) = self.gauss_this_motherfucker(b"X".as_slice());
        format!("{x},{y}")
    }

    fn gauss_this_motherfucker(&self, key: &[u8]) -> (i32, i32) {
        const RHS: usize = 960 - 1;
        let variable = *self.map.get(key).unwrap();
        let mut x_matrix = Matrix::<960, f32>::default();
        let mut y_matrix = Matrix::<960, f32>::default();

        for (index, instructions) in self.data.iter().enumerate() {
            for instruction in instructions.iter().copied() {
                match instruction {
                    Instruction::At(x, y) => {
                        x_matrix.push_row([
                            (index, 1.0),
                            (RHS, x as f32),
                        ]);
                        y_matrix.push_row([
                            (index, 1.0),
                            (RHS, y as f32),
                        ]);
                    }
                    Instruction::Between(a, b) => {
                        x_matrix.push_row([
                            (index, 2.0),
                            (a, -1.0),
                            (b, -1.0),
                        ]);
                        y_matrix.push_row([
                            (index, 2.0),
                            (a, -1.0),
                            (b, -1.0),
                        ]);
                    }
                    Instruction::From(from, x, y) => {
                        x_matrix.push_row([
                            (index, 1.0),
                            (from, -1.0),
                            (RHS, x as f32),
                        ]);
                        y_matrix.push_row([
                            (index, 1.0),
                            (from, -1.0),
                            (RHS, y as f32),
                        ]);
                    }
                }
            }
        }

        x_matrix.gauss_jordan_elimination(almost_zero);
        y_matrix.gauss_jordan_elimination(almost_zero);

        for i in 0..x_matrix.0.len() {
            if !almost_zero(x_matrix[i][variable]) {
                return (x_matrix[i][RHS].round() as i32, y_matrix[i][RHS].round() as i32);
            }
        }

        panic!("no solution")
    }

    fn execute_instruction(&self, key: usize) -> (i32, i32) {
        match self.data[key][0] {
            Instruction::At(x, y) => {
                (x, y)
            }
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
            Entry::Occupied(e) => {
                *e.get()
            }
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
        Self{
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
}
