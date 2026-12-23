//! The routing agent as its own process.

use std::process::ExitCode;

use routing_agent::Routing;

#[tokio::main]
async fn main() -> ExitCode {
    match fleet_bus::standalone::run(Routing::boot).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
