//! The customs agent as its own process.

use std::process::ExitCode;

use customs_agent::Customs;

#[tokio::main]
async fn main() -> ExitCode {
    match fleet_bus::standalone::run(Customs::boot).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
