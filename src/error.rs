use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use thiserror::Error;

use crate::tautulli::envelope::error_envelope;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("invalid Tautulli API key")]
    Unauthorized,

    #[error("missing required parameter `{0}`")]
    MissingParam(&'static str),

    #[error("unknown Tautulli command `{0}`")]
    UnknownCommand(String),

    #[error("Tracearr upstream error: {0}")]
    Upstream(String),

    #[error("Tracearr returned status {status}: {body}")]
    UpstreamStatus { status: StatusCode, body: String },

    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::MissingParam(_) | AppError::UnknownCommand(_) => StatusCode::BAD_REQUEST,
            AppError::Upstream(_) | AppError::UpstreamStatus { .. } => StatusCode::BAD_GATEWAY,
            AppError::Reqwest(_) | AppError::Other(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        tracing::warn!(error = %self, "request failed");

        let message = self.to_string();
        // Tautulli always answers 200 with `result: error` in the envelope so
        // permissive clients (LunaSea) don't surface raw HTTP errors. Match that.
        let body = error_envelope(&message, json!(null));
        (StatusCode::OK, Json(body)).into_response().tap_status(status)
    }
}

trait ResponseExt {
    fn tap_status(self, status: StatusCode) -> Self;
}

impl ResponseExt for Response {
    fn tap_status(mut self, status: StatusCode) -> Self {
        if status != StatusCode::OK {
            tracing::debug!(?status, "mapped upstream/error status to 200 with error envelope");
        }
        *self.status_mut() = StatusCode::OK;
        self
    }
}

pub type AppResult<T> = Result<T, AppError>;
