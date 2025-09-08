use std::fmt::Display;
use std::str::FromStr;
use std::string::ToString;

use super::AppError;
use super::roman_numeral::*;

/// A sequence (or string) of Roman Numerals in left-to-right order
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RomanSequence {
    value: Vec<RomanNumeral>,
}

impl Display for RomanSequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let helper = |mut acc: String, x: String| -> String {
            acc.push_str(&x);
            acc
        };

        let to_print = self
            .value
            .iter()
            .map(|x| x.to_string())
            .fold(String::with_capacity(self.value.len()), helper);
        write!(f, "{}", to_print)
    }
}

impl FromStr for RomanSequence {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.to_owned().to_ascii_uppercase();

        s.trim()
            .chars()
            .filter(|c| !['_', ','].contains(c))
            .map(|c| c.to_string())
            .map(|s| s.parse::<RomanNumeral>())
            .collect::<Result<Vec<RomanNumeral>, _>>()
            .map_err(|_| AppError::RomanParse)
            .map(|v| RomanSequence { value: v })
    }
}

impl RomanSequence {
    /// Give an &[Option<RomanNumeral>], extends with any
    /// value that does exist.
    fn extend_with_slice_of_maybe(&mut self, slice: &[Option<RomanNumeral>]) {
        slice.iter().flatten().for_each(|&x| self.value.push(x))
    }
    fn new() -> Self {
        RomanSequence { value: Vec::new() }
    }
    fn with_capacity(capacity: usize) -> Self {
        RomanSequence {
            value: Vec::with_capacity(capacity),
        }
    }
}

impl TryFrom<i64> for RomanSequence {
    type Error = AppError;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value > 3_999 || value < 1 {
            return Err(AppError::ArabicBounds);
        }
        let value = u64::try_from(value).expect("Value between 1 and 3_999 should fit inside u64.");

        let roman_pair_to_digit = |(lesser, greater): (Option<RomanNumeral>, RomanNumeral)| {
            u64::from(
                lesser
                    .map(|x| u16::from(greater) - u16::from(x))
                    .unwrap_or(u16::from(greater)),
            )
        };
        let make_maybe_slice =
            |(lesser, greater): (Option<RomanNumeral>, RomanNumeral)| [lesser, Some(greater)];

        let mut rev_additives = RomanNumeral::additives()
            .collect::<Vec<(Option<RomanNumeral>, RomanNumeral)>>()
            .into_iter()
            .rev();

        Ok(rev_additives
            .fold((RomanSequence::with_capacity(9), value), |mut acc, x| {
                let roman_value = roman_pair_to_digit(x);
                let count = acc.1 / roman_value;
                for _ in 0..count {
                    acc.0.extend_with_slice_of_maybe(&make_maybe_slice(x));
                }
                (acc.0, acc.1 - (count * roman_value))
            })
            .0)
    }
}
impl From<RomanSequence> for u16 {
    fn from(rs: RomanSequence) -> Self {
        let list = rs.value;

        let helper = |(&current, maybe_next): (&RomanNumeral, Option<&RomanNumeral>)| {
            if Some(&current) < maybe_next {
                0_u16.wrapping_sub(u16::from(current))
            } else {
                u16::from(current)
            }
        };

        list.iter()
            .enumerate()
            .map(|(a, b)| (b, list.get(a + 1)))
            .map(helper)
            .fold(0, |acc, x| acc.wrapping_add(x))
    }
}
