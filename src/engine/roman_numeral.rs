enum RomanNumeral {
    I,
    V,
    X,
    L,
    C,
    D,
    M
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
            M => 1000
        }
    }
}