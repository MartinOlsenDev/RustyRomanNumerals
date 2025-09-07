use std::iter;

use strum;
use strum::IntoEnumIterator;

/// A representation of a single Roman Numeral (I, V, X, etc.)
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    strum::EnumString,
    strum::Display,
    strum::EnumIter,
)]
#[strum(ascii_case_insensitive)]
pub enum RomanNumeral {
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

impl From<RomanNumeral> for u16 {
    fn from(value: RomanNumeral) -> Self {
        use RomanNumeral::*;
        match value {
            I => 1,
            V => 5,
            X => 10,
            L => 50,
            C => 100,
            D => 500,
            M => 1000,
        }
    }
}

impl RomanNumeral {
    /// Produces all one-ish Roman Numerals (I, X, C, M)
    fn one_ish_values() -> impl Iterator<Item = RomanNumeral> {
        RomanNumeral::iter().step_by(2)
    }
    /// Produces all five-ish Roman Numerals (V, L, D)
    fn five_ish_values() -> impl Iterator<Item = RomanNumeral> {
        RomanNumeral::iter().skip(1).step_by(2)
    }
    /// Produces all additive combinations of Roman Numerals; that is
    /// produces (None, I), (I, V), (None, V) (I, X), (None, X), (X, V), etc.
    /// Should be useable to implement greedy aglorithm.
    pub fn additives() -> impl Iterator<Item = (Option<RomanNumeral>, RomanNumeral)> {
        let helper = |one_base, five_base, next_one_base| {
            iter::once((None, one_base))
                .chain(iter::once((Some(one_base), five_base)))
                .chain(iter::once((None, five_base)))
                .chain(iter::once((Some(one_base), next_one_base)))
        };

        RomanNumeral::one_ish_values()
            .zip(RomanNumeral::five_ish_values())
            .zip(RomanNumeral::one_ish_values().skip(1))
            .flat_map(move |((one_base, five_base), next_one_base)| {
                helper(one_base, five_base, next_one_base)
            })
            .chain(iter::once((None, RomanNumeral::M)))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn first_two_of_additives_works() {
        let additives = RomanNumeral::additives();
        let additives: Vec<(Option<RomanNumeral>, RomanNumeral)> = additives.collect();
        assert_eq!(additives.get(0), Some(&(None, RomanNumeral::I)));
        assert_eq!(
            additives.get(1),
            Some(&(Some(RomanNumeral::I), RomanNumeral::V))
        )
    }
}
