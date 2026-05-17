use std::time::Duration;

use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use reqwest::{Client, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::tracearr::types::*;

#[derive(Clone)]
pub struct TracearrClient {
    http: Client,
    base_url: String,
    default_server_id: Option<String>,
}

impl TracearrClient {
    pub fn new(cfg: &Config) -> AppResult<Self> {
        let mut headers = HeaderMap::new();
        let auth = format!("Bearer {}", cfg.tracearr_token);
        let mut auth_val =
            HeaderValue::from_str(&auth).map_err(|e| AppError::Other(e.into()))?;
        auth_val.set_sensitive(true);
        headers.insert(AUTHORIZATION, auth_val);

        let http = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(cfg.request_timeout_secs))
            .user_agent(concat!("tautulli2tracearr/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(AppError::from)?;

        Ok(Self {
            http,
            base_url: cfg.tracearr_url.clone(),
            default_server_id: cfg.default_server_id.clone(),
        })
    }

    pub fn default_server_id(&self) -> Option<&str> {
        self.default_server_id.as_deref()
    }

    fn url(&self, path: &str) -> String {
        format!("{}/api/v1/public{}", self.base_url, path)
    }

    async fn get<Q, T>(&self, path: &str, query: &Q) -> AppResult<T>
    where
        Q: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let resp = self
            .http
            .get(self.url(path))
            .query(query)
            .send()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        Self::parse_json(resp).await
    }

    async fn post_json<B, T>(&self, path: &str, body: &B) -> AppResult<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let resp = self
            .http
            .post(self.url(path))
            .json(body)
            .send()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        Self::parse_json(resp).await
    }

    async fn parse_json<T: DeserializeOwned>(resp: reqwest::Response) -> AppResult<T> {
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AppError::UpstreamStatus { status, body });
        }
        resp.json::<T>()
            .await
            .map_err(|e| AppError::Upstream(format!("decoding upstream response: {e}")))
    }

    pub async fn health(&self) -> AppResult<Health> {
        self.get("/health", &[("_", "")]).await
    }

    pub async fn streams(&self, server_id: Option<&str>) -> AppResult<StreamsResponse> {
        let mut q: Vec<(&str, String)> = Vec::new();
        if let Some(id) = server_id.or(self.default_server_id()) {
            q.push(("serverId", id.to_string()));
        }
        self.get("/streams", &q).await
    }

    pub async fn history(
        &self,
        page: u64,
        page_size: u64,
        server_id: Option<&str>,
        state: Option<&str>,
        media_type: Option<&str>,
    ) -> AppResult<PaginatedResponse<HistoryEntry>> {
        let mut q: Vec<(&str, String)> = vec![
            ("page", page.to_string()),
            ("pageSize", page_size.to_string()),
        ];
        if let Some(id) = server_id.or(self.default_server_id()) {
            q.push(("serverId", id.to_string()));
        }
        if let Some(s) = state {
            q.push(("state", s.to_string()));
        }
        if let Some(m) = media_type {
            q.push(("mediaType", m.to_string()));
        }
        self.get("/history", &q).await
    }

    pub async fn users(
        &self,
        page: u64,
        page_size: u64,
        server_id: Option<&str>,
    ) -> AppResult<PaginatedResponse<TracearrUser>> {
        let mut q: Vec<(&str, String)> = vec![
            ("page", page.to_string()),
            ("pageSize", page_size.to_string()),
        ];
        if let Some(id) = server_id.or(self.default_server_id()) {
            q.push(("serverId", id.to_string()));
        }
        self.get("/users", &q).await
    }

    pub async fn activity(
        &self,
        period: Option<&str>,
        server_id: Option<&str>,
    ) -> AppResult<ActivityResponse> {
        let mut q: Vec<(&str, String)> = Vec::new();
        if let Some(p) = period {
            q.push(("period", p.to_string()));
        }
        if let Some(id) = server_id.or(self.default_server_id()) {
            q.push(("serverId", id.to_string()));
        }
        self.get("/activity", &q).await
    }

    #[allow(dead_code)]
    pub async fn stats(&self) -> AppResult<Value> {
        self.get("/stats", &[("_", "")]).await
    }

    #[allow(dead_code)]
    pub async fn stats_today(
        &self,
        timezone: Option<&str>,
        server_id: Option<&str>,
    ) -> AppResult<Value> {
        let mut q: Vec<(&str, String)> = Vec::new();
        if let Some(tz) = timezone {
            q.push(("timezone", tz.to_string()));
        }
        if let Some(id) = server_id.or(self.default_server_id()) {
            q.push(("serverId", id.to_string()));
        }
        self.get("/stats/today", &q).await
    }

    pub async fn terminate(&self, stream_id: &str, reason: &str) -> AppResult<TerminateResponse> {
        let path = format!("/streams/{stream_id}/terminate");
        let resp = self
            .http
            .post(self.url(&path))
            .json(&TerminateRequest { reason })
            .send()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        let status = resp.status();
        if status == StatusCode::NOT_FOUND {
            return Ok(TerminateResponse {
                success: false,
                session_id: Some(stream_id.to_string()),
                message: Some("session not found".to_string()),
            });
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AppError::UpstreamStatus { status, body });
        }
        resp.json::<TerminateResponse>()
            .await
            .map_err(|e| AppError::Upstream(format!("decoding terminate response: {e}")))
    }

    // Suppress dead-code warning when `post_json` is unused in the current call set.
    #[allow(dead_code)]
    pub async fn post_passthrough<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &Value,
    ) -> AppResult<T> {
        self.post_json(path, body).await
    }
}
