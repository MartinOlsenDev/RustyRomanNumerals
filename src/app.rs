use super::app_error;
use super::engine;

use app_error::AppError;
use engine::prelude::*;

use clap::Parser;

const LICENSE_TEXT: &str = include_str!("../LICENSE");

pub fn run() -> Result<(), AppError> {
    Cli::run()
}

#[derive(Parser)]
#[command(version, about, long_about = None, after_help = "Source code at: https://github.com/MartinOlsenDev/RustyRomanNumerals")]
struct Cli {
    /// Show the license file
    #[arg(long)]
    license: bool,
    /// Convert from Roman numerals to Arabic numerals
    #[arg(short = 'r', group = "mode")]
    roman_to_arabic: bool,
    /// Convert from Arabic numerals to Roman numerals
    #[arg(short = 'a', group = "mode")]
    arabic_to_roman: bool,
    /// Numeral to convert; without a mode option, this
    /// program will attempt to intelligently decide
    /// which mode should be used
    numeral: Option<String>,
}

impl Cli {
    fn run() -> Result<(), AppError> {
        let cli = Cli::parse();
        if cli.license {
            println!("{}", LICENSE_TEXT);
            return Ok(());
        }

        let numeral = cli.numeral.ok_or(AppError::NoInputNumeral)?;

        let computation_output = if cli.arabic_to_roman {
            arabic_string_to_roman_string(&numeral)
        } else if cli.roman_to_arabic {
            roman_string_to_arabic_string(&numeral)
        } else {
            arabic_string_to_roman_string(&numeral)
                .or_else(|e| match e {
                    AppError::ArabicBounds => return Err(e),
                    _ => roman_string_to_arabic_string(&numeral),
                })
                .map_err(|_| AppError::EitherParse)
        }?;

        println!("{}", computation_output);
        Ok(())
    }
}
