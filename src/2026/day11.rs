use common::aoc::Run;
use common::parser::{Parsable, Parser};

pub fn main(r: &mut Run, input: &[u8]) {
    let program: Program = r.run_parser(input).unwrap();

    r.run_part(1, || program.run(2026));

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
}

#[cfg(test)]
mod tests {
    use super::*;
}
