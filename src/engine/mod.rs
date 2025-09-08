mod roman_numeral;
mod roman_sequence;

use crate::AppError;

pub mod prelude {
    use super::roman_sequence::RomanSequence;
    pub use crate::app_error::AppError;

    #[allow(dead_code)]
    pub fn arabic_string_to_roman_string(s: &str) -> Result<String, AppError> {
        s.parse::<i64>()
            .map_err(|_| AppError::ArabicParse)
            .and_then(RomanSequence::try_from)
            .map(|x| x.to_string())
    }
    #[allow(dead_code)]
    pub fn roman_string_to_arabic_string(s: &str) -> Result<String, AppError> {
        s.parse::<RomanSequence>()
            .map(|x| u16::from(x))
            .map(|x| x.to_string())
    }
}

#[cfg(test)]
mod test {
    use super::prelude::*;
    use super::*;

    #[test]
    fn string_arabic_to_string_roman() {
        let input = "159";
        let result = "CLIX";
        assert_eq!(result, &arabic_string_to_roman_string(input).unwrap());
    }
    #[test]
    fn string_roman_to_string_arabic() {
        let input = "CLiX";
        let result = "159";
        assert_eq!(result, &roman_string_to_arabic_string(input).unwrap());
    }
}
