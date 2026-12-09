use std::process::ExitCode;

use koronuscript::cli;

fn main() -> ExitCode {
    match cli::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", koronuscript::error::format_error(&e));
            ExitCode::FAILURE
        }
    }
}
