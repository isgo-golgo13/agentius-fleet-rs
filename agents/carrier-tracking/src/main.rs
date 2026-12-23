//! The carrier tracking agent as its own process.

use std::process::ExitCode;

use carrier_tracking_agent::CarrierTracking;

#[tokio::main]
async fn main() -> ExitCode {
    match fleet_bus::standalone::run(CarrierTracking::boot).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
