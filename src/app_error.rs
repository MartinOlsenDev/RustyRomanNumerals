#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppError {
    RomanParse,
    ArabicParse,
    EitherParse,
    ArabicBounds,
    NoInputNumeral,
}

impl AppError {
    pub fn error_message(&self) -> &str {
        match self {
            AppError::RomanParse => {
                "RustyRomanNumeral: The input could not be parsed as Roman Numeral."
            }
            AppError::ArabicParse => {
                "RustyRomanNumeral: The input could not be parsed as an Arabic Numeral"
            }
            AppError::EitherParse => {
                "RustyRomanNumeral: The input could not be parsed as either a Roman Numeral nor an Arabic Numeral."
            }
            AppError::ArabicBounds => {
                "RustyRomanNumeral: The input number exceeded the maximum Roman Numeral, 3,999 <=> MMMCMXCIX."
            }
            AppError::NoInputNumeral => {
                "RustyRomanNumeral: Missing operand\nTry 'RustyRomanNumeral --help' for more information."
            }
        }
    }
}
