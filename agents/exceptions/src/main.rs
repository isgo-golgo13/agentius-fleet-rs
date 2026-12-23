//! The exceptions agent as its own process.

use std::process::ExitCode;

use exceptions_agent::Exceptions;

#[tokio::main]
async fn main() -> ExitCode {
    match fleet_bus::standalone::run(Exceptions::boot).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
