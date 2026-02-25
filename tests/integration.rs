// Copyright (c) 2025 Erwan Patrick Legrand

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    routing::get,
};
use serde_json::json;
use tower::ServiceExt;

/// Root endpoint for testing
async fn test_root() -> &'static str {
    "Axum Server Template - Production Ready!"
}

/// Health check endpoint for testing
async fn test_health_check() -> axum::Json<serde_json::Value> {
    axum::Json(json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "version": "0.1.0",
    }))
}

/// Create a test router for integration tests
fn create_test_app() -> Router {
    Router::new()
        .route("/", get(test_root))
        .route("/health", get(test_health_check))
}

#[tokio::test]
async fn test_root_endpoint() {
    let app = create_test_app();

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = String::from_utf8(body_bytes.to_vec()).unwrap();

    assert_eq!(body, "Axum Server Template - Production Ready!");
}

#[tokio::test]
async fn test_health_check_endpoint() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = String::from_utf8(body_bytes.to_vec()).unwrap();

    // Parse the JSON response
    let health_data: serde_json::Value = serde_json::from_str(&body).unwrap();

    assert_eq!(health_data["status"], "healthy");
    assert!(health_data["timestamp"].is_string());
    assert!(health_data["version"].is_string());
}

#[tokio::test]
async fn test_nonexistent_route() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/nonexistent")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_health_check_content_type() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    // Check that the content type is JSON
    let headers = response.headers();
    assert!(headers.contains_key("content-type"));
    assert!(
        headers["content-type"]
            .to_str()
            .unwrap()
            .contains("application/json")
    );
}
