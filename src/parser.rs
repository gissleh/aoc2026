use num::traits::MulAddAssign;
use std::ops::{BitOrAssign, Neg, ShlAssign};

#[derive(Copy, Clone)]
pub struct Parser<'i> {
    input: &'i [u8],
}

pub trait Parsable<'i>: Sized {
    fn parse(input: &mut Parser<'i>) -> Option<Self>;

    #[inline]
    fn parse_raw(data: &'i [u8]) -> Option<Self> {
        Self::parse(&mut Parser::new(data))
    }
}

impl<'i> Parser<'i> {
    #[inline]
    pub fn new(input: &'i [u8]) -> Self {
        Self { input }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.input.is_empty()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.input.len()
    }

    #[inline]
    pub fn everything(&mut self) -> Option<&'i [u8]> {
        if !self.is_empty() {
            let data = self.input;
            self.input = &self.input[data.len()..];
            Some(data)
        } else {
            None
        }
    }

    #[inline]
    pub fn unsigned_integer<T: From<u8> + Copy + MulAddAssign>(&mut self) -> Option<T> {
        let ten = T::from(10);
        let mut value = T::from(self.digit()?);
        while let Some(b) = self.digit() {
            value.mul_add_assign(ten, T::from(b));
        }
        Some(value)
    }

    #[inline]
    pub fn unsigned_hex_integer<T: From<u8> + Copy + BitOrAssign + ShlAssign<u32>>(
        &mut self,
    ) -> Option<T> {
        let mut value = T::from(self.hex_digit()?);
        while let Some(b) = self.hex_digit() {
            value.shl_assign(4);
            value.bitor_assign(T::from(b));
        }
        Some(value)
    }

    #[inline]
    pub fn signed_integer<T: From<u8> + Neg<Output = T> + Copy + MulAddAssign>(
        &mut self,
    ) -> Option<T> {
        let ten = T::from(10);
        let negative = self.expect_byte(b'-').is_some();
        if !negative {
            // Just discard a +
            self.expect_byte(b'+');
        }
        let mut value = T::from(self.digit()?);
        while let Some(b) = self.digit() {
            value.mul_add_assign(ten, T::from(b));
        }
        if negative {
            Some(value.neg())
        } else {
            Some(value)
        }
    }

    #[inline]
    pub fn byte_if<F: Fn(&u8) -> bool>(&mut self, condition: F) -> Option<u8> {
        match self.input.get(0) {
            Some(b) if condition(b) => {
                self.input = &self.input[1..];
                Some(*b)
            }
            _ => None,
        }
    }

    #[inline]
    pub fn letter(&mut self) -> Option<u8> {
        self.byte_if(|b| b.is_ascii_alphabetic())
    }

    #[inline]
    pub fn uppercase_letter(&mut self) -> Option<u8> {
        self.byte_if(|b| b.is_ascii_uppercase())
    }

    #[inline]
    pub fn lowercase_letter(&mut self) -> Option<u8> {
        self.byte_if(|b| b.is_ascii_lowercase())
    }

    #[inline]
    pub fn digit(&mut self) -> Option<u8> {
        self.byte_if(|b| b.is_ascii_digit()).map(|d| d - b'0')
    }

    #[inline]
    pub fn hex_digit(&mut self) -> Option<u8> {
        let digit = self.byte()?;
        match digit {
            b'0'..=b'9' => Some(digit - b'0'),
            b'a'..=b'f' => Some(digit - b'a' + 10),
            b'A'..=b'F' => Some(digit - b'A' + 10),
            _ => None,
        }
    }

    #[inline]
    pub fn hex_byte(&mut self) -> Option<u8> {
        Some(self.hex_digit()? << 4 | self.hex_digit()?)
    }

    #[inline]
    pub fn bytes_while<F: Fn(&u8) -> bool>(&mut self, condition: F) -> Option<&'i [u8]> {
        match self.input.get(0) {
            Some(b) if condition(b) => {
                for i in 1..self.input.len() {
                    if !condition(&self.input[i]) {
                        let res = &self.input[..i];
                        self.input = &self.input[i..];
                        return Some(res);
                    }
                }

                let res = self.input;
                self.input = &self.input[self.input.len()..];
                Some(res)
            }
            _ => None,
        }
    }

    #[inline]
    pub fn word(&mut self) -> Option<&'i [u8]> {
        self.bytes_while(|v| v.is_ascii_alphabetic())
    }

    #[inline]
    pub fn lowercase_word(&mut self) -> Option<&'i [u8]> {
        self.bytes_while(|v| v.is_ascii_lowercase())
    }

    #[inline]
    pub fn uppercase_word(&mut self) -> Option<&'i [u8]> {
        self.bytes_while(|v| v.is_ascii_uppercase())
    }

    #[inline]
    pub fn line(&mut self) -> Option<&'i [u8]> {
        let line = self.bytes_while(|v| *v != b'\n')?;
        self.expect_byte(b'\n');
        Some(line)
    }

    #[inline]
    pub fn paragraph(&mut self) -> Option<&'i [u8]> {
        for i in 1..self.input.len() {
            if self.input[i] == b'\n' && self.input[i - 1] == b'\n' {
                let res = &self.input[..i];
                self.input = &self.input[i + 1..];
                return Some(res);
            }
        }

        let res = self.input;
        self.input = &self.input[self.input.len()..];
        Some(res)
    }

    #[inline]
    pub fn byte(&mut self) -> Option<u8> {
        match self.input.get(0) {
            Some(b) => {
                self.input = &self.input[1..];
                Some(*b)
            }
            _ => None,
        }
    }

    #[inline]
    pub fn expect_byte(&mut self, byte: u8) -> Option<()> {
        match self.input.get(0) {
            Some(b) if *b == byte => {
                self.input = &self.input[1..];
                Some(())
            }
            _ => None,
        }
    }

    #[inline]
    pub fn expect_bytes(&mut self, predicate: &[u8]) -> Option<()> {
        match self.input.strip_prefix(predicate) {
            Some(next) => {
                self.input = next;
                Some(())
            }
            None => None,
        }
    }

    #[inline]
    pub fn parse<P: Parsable<'i>>(&mut self) -> Option<P> {
        let old = *self;
        match P::parse(self) {
            Some(res) => Some(res),
            None => {
                *self = old;
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_and_bytes() {
        let mut parser = Parser {
            input: b"123, 643, -117",
        };
        assert_eq!(parser.unsigned_integer::<i16>(), Some(123));
        assert_eq!(parser.expect_byte(b','), Some(()));
        assert_eq!(parser.expect_byte(b','), None);
        assert_eq!(parser.expect_byte(b' '), Some(()));
        assert_eq!(parser.unsigned_integer::<u64>(), Some(643));
        assert_eq!(parser.expect_bytes(b"blurg"), None);
        assert_eq!(parser.expect_bytes(b", "), Some(()));
        assert_eq!(parser.unsigned_integer::<u32>(), None);
        assert_eq!(parser.signed_integer::<i32>(), Some(-117));
    }

    #[test]
    fn parse_trait() {
        #[derive(PartialEq, Debug, Eq)]
        struct Test {
            width: u32,
            height: u32,
            color: [u8; 3],
        }

        impl<'i> Parsable<'i> for Test {
            fn parse(parser: &mut Parser<'i>) -> Option<Self> {
                let width = parser.unsigned_integer()?;
                parser.expect_byte(b'x')?;
                let height = parser.unsigned_integer()?;
                parser.expect_bytes(b" #")?;
                let color = [
                    parser.hex_digit()? * 16 + parser.hex_digit()?,
                    parser.hex_digit()? * 16 + parser.hex_digit()?,
                    parser.hex_digit()? * 16 + parser.hex_digit()?,
                ];
                Some(Self {
                    width,
                    height,
                    color,
                })
            }
        }

        assert_eq!(
            (Parser {
                input: b"32x76 #ffc125"
            })
            .parse::<Test>(),
            Some(Test {
                width: 32,
                height: 76,
                color: [0xff, 0xc1, 0x25],
            })
        );
        assert_eq!(
            (Parser {
                input: b"75x-17 #abcdef"
            })
            .parse::<Test>(),
            None
        );
        assert_eq!(
            (Parser {
                input: b"75x17 #abcde"
            })
            .parse::<Test>(),
            None
        );
    }

    #[test]
    fn parse_trait_2023_19() {
        #[derive(PartialEq, Debug, Eq)]
        struct Check<'i> {
            name: &'i [u8],
            condition_key: u8,
            condition_op: Op,
            on_success: &'i [u8],
            on_failure: &'i [u8],
        }
        impl<'i> Parsable<'i> for Check<'i> {
            fn parse(input: &mut Parser<'i>) -> Option<Self> {
                let name = input.word()?;
                println!("{}", String::from_utf8_lossy(name));
                input.expect_byte(b'{')?;
                let condition_key = input.lowercase_letter()?;
                let condition_op = input.parse()?;
                input.expect_byte(b':')?;
                let on_success = input.word()?;
                input.expect_byte(b',')?;
                let on_failure = input.word()?;
                input.expect_byte(b'}')?;
                Some(Self {
                    name,
                    condition_key,
                    condition_op,
                    on_success,
                    on_failure,
                })
            }
        }

        #[derive(PartialEq, Debug, Eq)]
        enum Op {
            LessThan(u16),
            GreaterThan(u16),
        }
        impl<'i> Parsable<'i> for Op {
            fn parse(input: &mut Parser<'i>) -> Option<Self> {
                let op = input.byte_if(|b| *b == b'>' || *b == b'<')?;
                let value = input.unsigned_integer()?;
                match op {
                    b'>' => Some(Self::GreaterThan(value)),
                    b'<' => Some(Self::LessThan(value)),
                    _ => unreachable!(),
                }
            }
        }

        assert_eq!(
            Check::parse(&mut Parser::new(b"px{a<2006:qkq,A}")),
            Some(Check {
                name: b"px",
                condition_key: b'a',
                condition_op: Op::LessThan(2006),
                on_success: b"qkq",
                on_failure: b"A",
            })
        );
    }
}
