use std::env;
use std::net::SocketAddr;

use anyhow::{Context, Result, bail};

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub tracearr_url: String,
    pub tracearr_token: String,
    pub tautulli_api_key: String,
    pub default_server_id: Option<String>,
    pub request_timeout_secs: u64,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let bind_addr: SocketAddr = env::var("BIND_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:8181".to_string())
            .parse()
            .context("BIND_ADDR is not a valid socket address")?;

        let tracearr_url = env::var("TRACEARR_URL")
            .context("TRACEARR_URL must be set (e.g. https://tracearr.example.com)")?
            .trim_end_matches('/')
            .to_string();

        let tracearr_token = env::var("TRACEARR_TOKEN")
            .context("TRACEARR_TOKEN must be set (Bearer token: trr_pub_…)")?;
        if !tracearr_token.starts_with("trr_pub_") {
            tracing::warn!(
                "TRACEARR_TOKEN does not start with `trr_pub_` — Tracearr will likely reject it"
            );
        }

        let tautulli_api_key = env::var("TAUTULLI_API_KEY")
            .context("TAUTULLI_API_KEY must be set (the key clients send as ?apikey=…)")?;
        if tautulli_api_key.is_empty() {
            bail!("TAUTULLI_API_KEY must not be empty");
        }

        let default_server_id = env::var("TRACEARR_SERVER_ID").ok().filter(|v| !v.is_empty());

        let request_timeout_secs = env::var("REQUEST_TIMEOUT_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);

        Ok(Self {
            bind_addr,
            tracearr_url,
            tracearr_token,
            tautulli_api_key,
            default_server_id,
            request_timeout_secs,
        })
    }
}
