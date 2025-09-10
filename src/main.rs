mod app_error;
mod app;
mod engine;
use app_error::AppError;

fn main() {
    if let Err(error) = app::Cli::run() {
        println!("{}", error.error_message());
    }
}
