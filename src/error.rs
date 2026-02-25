// Copyright (c) 2025 Erwan Patrick Legrand

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::Utc;
use serde_json::json;

/// Application result type
pub type Result<T> = std::result::Result<T, Error>;

/// Application error types for the Axum server
/// This enum defines all possible error conditions that can occur
/// in the application and provides proper HTTP response mappings
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("TLS error: {0}")]
    Tls(String),
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let (status, error_message, details) = match self {
            Self::Config(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Configuration error",
                e.to_string(),
            ),
            Self::Io(e) => (StatusCode::INTERNAL_SERVER_ERROR, "IO error", e.to_string()),
            Self::Tls(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "TLS configuration error",
                e,
            ),
        };

        let body = Json(json!({
            "error": error_message,
            "message": details,
            "timestamp": Utc::now().to_rfc3339(),
        }));

        (status, body).into_response()
    }
}
