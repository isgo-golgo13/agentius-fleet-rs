//! Server settings, read from the environment.

use std::env;
use std::path::PathBuf;

use anyhow::bail;

/// Everything the server reads at boot.
#[derive(Debug, Clone)]
pub struct Settings {
    /// `BIND`: listen address. Default `0.0.0.0:8080`.
    pub bind: String,
    /// `AGENT_ENV`: the deployment's environment label (`non-prod`,
    /// `pre-prod`, `uat`, `prod`). Default `non-prod`.
    pub environment: String,
    /// `FRONTEND_DIST`: the trunk output directory.
    pub frontend_dist: PathBuf,
    /// `TIKV_PD_ENDPOINTS`: comma-separated PD endpoints. Unset: in-process
    /// memory, lost on restart.
    pub tikv_pd_endpoints: Vec<String>,
}

fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

impl Settings {
    /// Read every setting, failing on the first malformed one.
    pub fn from_env() -> anyhow::Result<Self> {
        let environment = var("AGENT_ENV").unwrap_or_else(|| "non-prod".to_owned());
        if !matches!(
            environment.as_str(),
            "non-prod" | "pre-prod" | "uat" | "prod"
        ) {
            bail!("AGENT_ENV is `{environment}`; use non-prod, pre-prod, uat or prod");
        }
        Ok(Self {
            bind: var("BIND").unwrap_or_else(|| "0.0.0.0:8080".to_owned()),
            environment,
            frontend_dist: var("FRONTEND_DIST").map_or_else(
                || PathBuf::from("crates/fleet-frontend/dist"),
                PathBuf::from,
            ),
            tikv_pd_endpoints: var("TIKV_PD_ENDPOINTS")
                .map(|value| {
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|item| !item.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
        })
    }
}
