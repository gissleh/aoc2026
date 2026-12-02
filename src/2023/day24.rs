use common::aoc::Run;
use common::parser::{Parsable, Parser};
use std::fmt::{Display, Formatter};

pub fn main(r: &mut Run, data: &[u8]) {
    let map = r.run_parser::<Hailstorm>(data).unwrap();

    r.add_info("Hailstones", map.stones.len());
}

struct Hailstorm {
    stones: Vec<Hailstone>,
}

impl<'i> Parsable<'i> for Hailstorm {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut stones = Vec::new();
        while let Some(hailstone) = input.parse() {
            stones.push(hailstone);
        }

        Some(Hailstorm { stones })
    }
}

struct Hailstone {
    pos: (i64, i64, i64),
    vel: (i64, i64, i64),
}

impl Hailstone {
    #[inline]
    fn xy(&self) -> Hailstone2D {
        Hailstone2D {
            pos: (self.pos.0, self.pos.1),
            vel: (self.pos.0, self.pos.1),
        }
    }
}

impl Display for Hailstone {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let Self {
            pos: (px, py, pz),
            vel: (vx, vy, vz),
        } = self;
        write!(f, "{px}, {py}, {pz} @ {vx}, {vy}, {vz}")
    }
}

impl<'i> Parsable<'i> for Hailstone {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let px = input.unsigned_integer()?;
        input.expect_bytes(b", ")?;
        let py = input.unsigned_integer()?;
        input.expect_bytes(b", ")?;
        let pz = input.unsigned_integer()?;
        input.expect_bytes(b" @ ")?;
        let vx = input.signed_integer()?;
        input.expect_bytes(b", ")?;
        let vy = input.signed_integer()?;
        input.expect_bytes(b", ")?;
        let vz = input.signed_integer()?;
        input.expect_byte(b'\n')?;

        Some(Self {
            pos: (px, py, pz),
            vel: (vx, vy, vz),
        })
    }
}

struct Hailstone2D {
    pos: (i64, i64),
    vel: (i64, i64),
}

impl Hailstone2D {
    fn generate_equations(&self, other: &Hailstone2D) -> Option<(i64, i64, i64)> {
        let (x1, y1) = self.pos;
        let (vx1, vy1) = self.vel;
        let (x2, y2) = other.pos;
        let (vx2, vy2) = other.vel;

        let denom = vx1 * vy2 - vy1 * vx2;
        if denom == 0 {
            return None;
        }

        let num1 = (x2 - x1) * vy2 - (y2 - y1) * vx2;
        let num2 = (x2 - x1) * vy1 - (y2 - y1) * vx1;

        if denom > 0 {
            if num1 < 0 && num2 < 0 {
                return None;
            }
        } else {
            if num1 > 0 && num2 > 0 {
                return None;
            }
        }

        Some((num1, num2, denom))
    }
}
