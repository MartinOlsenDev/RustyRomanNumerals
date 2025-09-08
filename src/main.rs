mod app_error;
mod engine;
use app_error::AppError;
use engine::prelude::*;

use std::borrow::Cow;

use clap::{Parser};

const LICENSE_TEXT: &str = include_str!("../LICENSE");

fn main() {
    let cli = Cli::parse();
    if cli.license {
        println!("{}", LICENSE_TEXT);
        std::process::exit(0);
    }

    let numeral = match cli.numeral {
        None => {
            eprintln!("RustyRomanNumeral: Missing operand\nTry 'RustyRomanNumeral --help' for more information.");
            std::process::exit(-1);
        }
        Some(ref numeral) => numeral,
    };

    let maybe_output_string = if cli.arabic_to_roman {
        arabic_string_to_roman_string(numeral)
    } else if cli.roman_to_arabic {
        roman_string_to_arabic_string(numeral)
    } else {
        arabic_string_to_roman_string(numeral).or_else(|_| roman_string_to_arabic_string(numeral))
    };

    let output_string: Cow<'_, str> = match maybe_output_string {
        Ok(ref s) => Cow::from(s),
        Err(_) => Cow::from("The app had a problem."),
    };
    println!("{}", output_string);
    match maybe_output_string {
        Ok(_) => std::process::exit(0),
        Err(_) => std::process::exit(-1),
    };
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
