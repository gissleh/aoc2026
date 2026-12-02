use crate::parser::{Parsable, Parser};
use num::FromPrimitive;
use num::cast::AsPrimitive;
use std::fmt::{Debug, Display, Formatter};

#[derive(Clone, Default, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct FixedUCWordKey<const N: usize>(u32);

impl<const N: usize> FixedUCWordKey<N> {
    pub const SIZE: usize = 26usize.pow(N as u32);

    #[inline]
    pub fn to_letters(&self) -> [u8; N] {
        let mut res = [b'A'; N];
        let mut curr = self.0;
        for i in (0..N).rev() {
            res[i] += (curr % 26) as u8;
            curr /= 26;
        }

        res
    }
}

impl FixedUCWordKey<2> {
    pub const fn new_2(value: [u8; 2]) -> Self {
        Self((value[0] - b'A') as u32 * 26 + (value[1] - b'A') as u32)
    }
}

impl FixedUCWordKey<3> {
    pub const fn new_3(value: [u8; 3]) -> Self {
        Self(
            (value[0] - b'A') as u32 * 26 * 26
                + (value[1] - b'A') as u32 * 26
                + (value[2] - b'A') as u32,
        )
    }
}

impl FixedUCWordKey<4> {
    pub const fn new_4(value: [u8; 4]) -> Self {
        Self(
            (value[0] - b'A') as u32 * 26 * 26 * 26
                + (value[1] - b'A') as u32 * 26 * 26
                + (value[2] - b'A') as u32 * 26
                + (value[3] - b'A') as u32,
        )
    }
}

impl FixedUCWordKey<5> {
    pub const fn new_5(value: [u8; 5]) -> Self {
        Self(
            (value[0] - b'A') as u32 * 26 * 26 * 26 * 26
                + (value[1] - b'A') as u32 * 26 * 26 * 26
                + (value[2] - b'A') as u32 * 26 * 26
                + (value[3] - b'A') as u32 * 26
                + (value[4] - b'A') as u32,
        )
    }
}

impl FixedUCWordKey<6> {
    pub const fn new_6(value: [u8; 6]) -> Self {
        Self(
            (value[0] - b'A') as u32 * 26 * 26 * 26 * 26 * 26
                + (value[1] - b'A') as u32 * 26 * 26 * 26 * 26
                + (value[2] - b'A') as u32 * 26 * 26 * 26
                + (value[3] - b'A') as u32 * 26 * 26
                + (value[4] - b'A') as u32 * 26
                + (value[5] - b'A') as u32,
        )
    }
}

impl<const N: usize> AsPrimitive<usize> for FixedUCWordKey<N> {
    #[inline(always)]
    fn as_(self) -> usize {
        self.0 as usize
    }
}

impl<const N: usize> FromPrimitive for FixedUCWordKey<N> {
    #[inline(always)]
    fn from_i64(n: i64) -> Option<Self> {
        Some(Self(n as u32))
    }

    #[inline(always)]
    fn from_u32(n: u32) -> Option<Self> {
        Some(Self(n))
    }

    #[inline(always)]
    fn from_u64(n: u64) -> Option<Self> {
        Some(Self(n as u32))
    }
}

impl<const N: usize> From<usize> for FixedUCWordKey<N> {
    #[inline(always)]
    fn from(value: usize) -> Self {
        Self(value as u32)
    }
}

impl<const N: usize> Into<usize> for FixedUCWordKey<N> {
    #[inline(always)]
    fn into(self) -> usize {
        self.0 as usize
    }
}

impl<'i> Parsable<'i> for FixedUCWordKey<2> {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self::new_2([
            input.uppercase_letter()?,
            input.uppercase_letter()?,
        ]))
    }
}

impl<'i> Parsable<'i> for FixedUCWordKey<3> {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self::new_3([
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
        ]))
    }
}

impl<'i> Parsable<'i> for FixedUCWordKey<4> {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self::new_4([
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
        ]))
    }
}

impl<'i> Parsable<'i> for FixedUCWordKey<5> {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self::new_5([
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
        ]))
    }
}

impl<'i> Parsable<'i> for FixedUCWordKey<6> {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self::new_6([
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
            input.uppercase_letter()?,
        ]))
    }
}

impl<const N: usize> Display for FixedUCWordKey<N> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.to_letters()))
    }
}

impl<const N: usize> Debug for FixedUCWordKey<N> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("LetterKey(")?;
        f.write_str(&String::from_utf8_lossy(&self.to_letters()))?;
        f.write_str(")")
    }
}

/// WordKey implements a key treating a 1-5 letter lowercase word as a base27 number.
#[derive(Clone, Default, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct LCWordKey(u32);

impl LCWordKey {
    pub const fn new(value: &[u8]) -> Self {
        match value.len() {
            0 => Self(0),
            1 => LCWordKey((value[0] - b'a' + 1) as u32),
            2 => LCWordKey(((value[0] - b'a' + 1) as u32) * 27 + (value[1] - b'a' + 1) as u32),
            3 => LCWordKey(
                ((value[0] - b'a' + 1) as u32) * 27 * 27
                    + ((value[1] - b'a' + 1) as u32) * 27
                    + (value[2] - b'a' + 1) as u32,
            ),
            4 => LCWordKey(
                ((value[0] - b'a' + 1) as u32) * 27 * 27 * 27
                    + ((value[1] - b'a' + 1) as u32) * 27 * 27
                    + ((value[2] - b'a' + 1) as u32) * 27
                    + (value[3] - b'a' + 1) as u32,
            ),
            5 => LCWordKey(
                ((value[0] - b'a' + 1) as u32) * 27 * 27 * 27 * 27
                    + ((value[1] - b'a' + 1) as u32) * 27 * 27 * 27
                    + ((value[2] - b'a' + 1) as u32) * 27 * 27
                    + ((value[3] - b'a' + 1) as u32) * 27
                    + (value[4] - b'a' + 1) as u32,
            ),
            6 => LCWordKey(
                ((value[0] - b'a' + 1) as u32) * 27 * 27 * 27 * 27 * 27
                    + ((value[1] - b'a' + 1) as u32) * 27 * 27 * 27 * 27
                    + ((value[2] - b'a' + 1) as u32) * 27 * 27 * 27
                    + ((value[3] - b'a' + 1) as u32) * 27 * 27
                    + ((value[4] - b'a' + 1) as u32) * 27
                    + (value[5] - b'a' + 1) as u32,
            ),
            _ => panic!("LCWord expected 5 or fewer characters"),
        }
    }

    pub const fn max_value_at(max_len: usize) -> usize {
        max_len.pow(max_len as u32)
    }
}

impl Into<usize> for LCWordKey {
    fn into(self) -> usize {
        self.0 as usize
    }
}

impl From<usize> for LCWordKey {
    fn from(value: usize) -> Self {
        Self(value as u32)
    }
}

impl<'i> Parsable<'i> for LCWordKey {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        Some(Self::new(input.bytes_while(|b| b.is_ascii_lowercase())?))
    }
}
