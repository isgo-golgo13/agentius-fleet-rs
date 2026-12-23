//! The inventory agent as its own process.

use std::process::ExitCode;

use inventory_agent::Inventory;

#[tokio::main]
async fn main() -> ExitCode {
    match fleet_bus::standalone::run(Inventory::boot).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
