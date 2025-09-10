mod app_error;
mod app;
mod engine;

use app_error::AppError;
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(error) = app::run() {
        eprintln!("{}", error.error_message());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
