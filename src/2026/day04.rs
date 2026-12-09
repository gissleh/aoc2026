use common::aoc::Run;
use common::parser::{Parsable, Parser};

pub fn main(r: &mut Run, input: &[u8]) {
    r.run_part(1, || part_1(input));
    r.run_part(2, || part_2(input));
}

fn part_1(input: &[u8]) -> u32 {
    input
        .split(|b| *b == b'\n')
        .map(|l| Barcode(l).shortest_instruction())
        .sum()
}

fn part_2(input: &[u8]) -> u32 {
    let mega_barcode = input
        .iter()
        .filter(|c| **c != b'\n')
        .copied()
        .collect::<Vec<_>>();

    Barcode(mega_barcode.as_slice()).shortest_instruction()
}

struct Barcode<'i>(&'i [u8]);

impl<'i> Barcode<'i> {
    fn shortest_instruction(&self) -> u32 {
        'search_loop: for i in 1..self.0.len() {
            for j in 0..i {
                let mut required_letter = b'?';
                for k in (j..self.0.len()).step_by(i) {
                    let curr = self.0[k];

                    if curr != b'?' && curr != required_letter {
                        if required_letter == b'?' {
                            required_letter = curr;
                        } else {
                            continue 'search_loop;
                        }
                    }
                }
            }

            return i as u32;
        }

        self.0.len() as u32
    }
}

impl<'i> Parsable<'i> for Barcode<'i> {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self(input.line()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barcode_shortest_instruction_works_on_examples() {
        assert_eq!(Barcode(b"o??v???y").shortest_instruction(), 5);
        assert_eq!(Barcode(b"??bg?v??").shortest_instruction(), 4);
        assert_eq!(Barcode(b"??b?????").shortest_instruction(), 1);
        assert_eq!(Barcode(b"???").shortest_instruction(), 1);
    }

    #[test]
    fn barcode_works_on_p2_example() {
        assert_eq!(
            Barcode(b"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r")
                .shortest_instruction(),
            16
        );
    }

    #[test]
    fn part_1_works_on_example() {
        const EXAMPLE: &[u8] = b"rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
        assert_eq!(part_1(EXAMPLE), 16);
    }

    #[test]
    fn part_2_works_on_example() {
        const EXAMPLE: &[u8] = b"rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(part_2(EXAMPLE), 16);
    }
}
