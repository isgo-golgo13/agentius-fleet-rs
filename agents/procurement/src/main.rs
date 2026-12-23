//! The procurement agent as its own process.

use std::process::ExitCode;

use procurement_agent::Procurement;

#[tokio::main]
async fn main() -> ExitCode {
    match fleet_bus::standalone::run(Procurement::boot).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
