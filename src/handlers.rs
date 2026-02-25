// Copyright (c) 2025 Erwan Patrick Legrand

use axum::Json;
use serde_json::json;

/// Root endpoint handler
/// Returns a simple welcome message
///
/// # Returns
/// A static string welcoming users to the application
pub async fn root() -> &'static str {
    "Axum Server Template - Production Ready!"
}

/// Health check endpoint handler
/// Returns JSON with application health status and metadata
///
/// # Returns
/// JSON response containing:
/// - status: "healthy" or error indication
/// - timestamp: ISO 8601 formatted timestamp
/// - version: Application version from Cargo.toml
pub async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "version": env!("CARGO_PKG_VERSION"),
    }))
}
