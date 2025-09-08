#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppError {
    RomanParse,
    ArabicParse,
    ArabicBounds,
    NoInputNumeral,
}
