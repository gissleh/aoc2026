use common::aoc::Run;
use common::parser::{Parsable, Parser};
use num_integer::sqrt;

pub fn main(r: &mut Run, input: &[u8]) {
    let pass_password = r.run_parser::<PassPassword>(input).unwrap();

    r.run_part(1, || pass_password.generate(None));
    r.run_part(2, || {
        pass_password.generate_with_minimal_offset(PUZZLE_OFFSET)
    });
}

struct PassPassword<'i> {
    seed: &'i [u8],
    start: usize,
    length: usize,
}

impl<'i> PassPassword<'i> {
    fn generate(&self, override_start: Option<usize>) -> String {
        let start = override_start.unwrap_or(self.start);
        let target_length = start + self.length;
        let mut seed = Vec::with_capacity(target_length * 2);
        seed.extend_from_slice(&self.seed);

        for step in 1.. {
            let start = step - 1;
            for i in (start..start + step).rev() {
                seed.push(seed[i]);
            }

            if seed.len() >= target_length {
                break;
            }
        }

        String::from_utf8_lossy(&seed[start - 1..start - 1 + self.length]).into_owned()
    }

    fn generate_with_minimal_offset(&self, offset: usize) -> String {
        self.generate_copying_down(offset + self.start)
    }

    fn generate_copying_down(&self, start: usize) -> String {
        let step = Self::calculate_step(start, self.seed.len());
        let src_start = step - 1;
        let src_end = src_start + step;
        let dst_start = self.seed.len() + (step * (step - 1)) / 2;
        let dst_end = dst_start + step;

        if dst_start < start && dst_end > start + self.seed.len() + 1 {
            let new_start = src_end - (start - dst_start) - self.seed.len() - 1;

            self.generate_copying_down(new_start)
                .into_chars()
                .rev()
                .collect()
        } else {
            self.generate(Some(start))
        }
    }

    /// Just the quadratic formula, IDK why it was correct with the -1 replaced with 1
    /// Replaces a for-loop going `1..` and checking if `start` falls in the dst span.
    #[inline]
    fn calculate_step(pos: usize, seed_length: usize) -> usize {
        (1 + sqrt(1 + 8 * (pos - seed_length))) / 2
    }
}

impl<'i> Parsable<'i> for PassPassword<'i> {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        input.expect_bytes(b"Seed: ")?;
        let seed = input.word()?;
        input.expect_bytes(b"\nPassword start: ")?;
        let start = input.unsigned_integer()?;
        input.expect_bytes(b"\nPassword length: ")?;
        let length = input.unsigned_integer()?;
        input.expect_byte(b'\n')?;
        Some(Self {
            seed,
            start,
            length,
        })
    }
}

const PUZZLE_OFFSET: usize = 100_000_000_000_000;

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: PassPassword = PassPassword {
        seed: b"abcde",
        start: 60,
        length: 8,
    };

    #[test]
    fn part_1_works_on_example() {
        assert_eq!(EXAMPLE.generate(None), "dceacbed".to_owned());
    }

    #[test]
    fn part_2_works_on_example() {
        assert_eq!(
            EXAMPLE.generate_with_minimal_offset(PUZZLE_OFFSET),
            "edebcaac".to_owned()
        );
    }
}
