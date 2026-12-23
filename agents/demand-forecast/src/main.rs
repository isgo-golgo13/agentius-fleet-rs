//! The demand forecast agent as its own process.

use std::process::ExitCode;

use demand_forecast_agent::DemandForecast;

#[tokio::main]
async fn main() -> ExitCode {
    match fleet_bus::standalone::run(DemandForecast::boot).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
