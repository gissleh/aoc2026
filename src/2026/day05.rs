use common::aoc::Run;
use common::parser::{Parsable, Parser};
use common::search::SearchSpace;

pub fn main(r: &mut Run, input: &[u8]) {
    let fancy_microwave = r.run_parser::<FancyMicrowave>(input).unwrap();

    r.run_part(1, || fancy_microwave.possible_numbers());
    r.run_part(2, || fancy_microwave.all_possible_numbers());

    r.add_info("Buttons", fancy_microwave.buttons.len());
}

struct FancyMicrowave {
    buttons: Vec<Button>,
}

impl FancyMicrowave {
    fn possible_numbers(&self) -> u32 {
        let mut total = 0;
        let mut seen_1 = [0u32; 320];
        let mut seen_2 = [0u32; 320];
        let mut seen = [0u32; 320];

        for button in self.buttons.iter() {
            let number = button.apply(0);
            if seen.mark_seen(number as usize) {
                total += number;
            }
            if !seen_1.mark_seen(number as usize) {
                continue;
            }

            for button in self.buttons.iter() {
                let number = button.apply(number);
                if seen.mark_seen(number as usize) {
                    total += number;
                }
                if !seen_2.mark_seen(number as usize) {
                    continue;
                }

                for button in self.buttons.iter() {
                    let number = button.apply(number);
                    if seen.mark_seen(number as usize) {
                        total += number;
                    }
                }
            }
        }

        total
    }

    fn all_possible_numbers(&self) -> u32 {
        let mut stack = Vec::with_capacity(4096 * 3);

        let mut total = 0;
        let mut seen = [0u32; 320];

        stack.push(0u32);
        while let Some(number) = stack.pop() {
            for button in self.buttons.iter() {
                let next = button.apply(number);
                if next >= 10000 {
                    continue;
                }
                if !seen.mark_seen(next as usize) {
                    continue;
                }

                total += next;
                stack.push(next);
            }
        }

        total
    }
}

impl<'i> Parsable<'i> for FancyMicrowave {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut buttons = Vec::with_capacity(32);
        while let Some(button) = input.parse() {
            buttons.push(button);
            input.expect_byte(b' ');
        }

        Some(Self { buttons })
    }
}

#[derive(Eq, PartialEq, Debug)]
enum Button {
    Digit(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    #[inline]
    fn apply(&self, number: u32) -> u32 {
        match self {
            Self::Digit(d) => number * 10 + *d,
            Self::Multiply(by) => number * *by,
            Self::Divide(by) => number / *by,
            Self::Replace(a, b) => {
                if *a == 0 && number == 0 {
                    return *b;
                }

                let mut curr = number;
                let mut res = 0;
                let mut fac = 1;

                while curr > 0 {
                    let mut digit = curr % 10;
                    if digit == *a {
                        digit = *b;
                    }

                    res += fac * digit;
                    curr /= 10;
                    fac *= 10;
                }

                res
            }
            Self::Octal => {
                let mut curr = number;
                let mut res = 0;
                let mut fac = 1;
                while curr > 0 {
                    res += (curr & 0b111) * fac;
                    curr >>= 3;
                    fac *= 10;
                }

                res
            }
            Self::Backspace => number / 10,
        }
    }
}

impl<'i> Parsable<'i> for Button {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        input.expect_byte(b'[')?;

        let mut res = None;

        if input.expect_byte(b'*').is_some() {
            res = Some(Self::Multiply(input.digit()? as u32));
        } else if input.expect_byte(b'/').is_some() {
            res = Some(Self::Divide(input.digit()? as u32));
        } else if let Some(digit) = input.digit() {
            if input.expect_bytes(b"->").is_some() {
                res = Some(Self::Replace(digit as u32, input.digit()? as u32))
            } else {
                res = Some(Self::Digit(digit as u32))
            }
        } else if input.expect_bytes(b"oct").is_some() {
            res = Some(Self::Octal)
        } else if input.expect_bytes(b"bksp").is_some() {
            res = Some(Self::Backspace)
        }

        input.expect_byte(b']');

        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_change_number_goodly() {
        assert_eq!(Button::Digit(9).apply(16), 169);
        assert_eq!(Button::Digit(9).apply(0), 9);
        assert_eq!(Button::Digit(7).apply(0), 7);
        assert_eq!(Button::Digit(5).apply(4392), 43925);
        assert_eq!(Button::Multiply(3).apply(123), 369);
        assert_eq!(Button::Multiply(3).apply(1000), 3000);
        assert_eq!(Button::Multiply(9).apply(9), 81);
        assert_eq!(Button::Divide(4).apply(1000), 250);
        assert_eq!(Button::Divide(5).apply(250), 50);
        assert_eq!(Button::Replace(3, 5).apply(1234567), 1254567);
        assert_eq!(Button::Replace(3, 2).apply(1334231), 1224221);
        assert_eq!(Button::Replace(0, 9).apply(90557000), 99557999);
        assert_eq!(Button::Replace(0, 8).apply(0), 8);
        assert_eq!(Button::Octal.apply(513), 1001);
        assert_eq!(Button::Octal.apply(4095), 7777);
        assert_eq!(Button::Octal.apply(32768), 100000);
        assert_eq!(Button::Octal.apply(35), 43);
        assert_eq!(Button::Backspace.apply(5894), 589);
        assert_eq!(Button::Backspace.apply(589), 58);
        assert_eq!(Button::Backspace.apply(58), 5);
        assert_eq!(Button::Backspace.apply(5), 0);
        assert_eq!(Button::Backspace.apply(81), 8);
    }

    #[test]
    fn part_1_works_on_example() {
        assert_eq!(
            Parser::new(b"[9] [*9] [/2] [1->9] [oct] [bksp]")
                .parse::<FancyMicrowave>()
                .unwrap()
                .possible_numbers(),
            4268,
        )
    }
}
