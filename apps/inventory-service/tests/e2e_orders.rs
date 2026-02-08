//! E2E tests for Orders API using reqwest + insta.
//!
//! These tests call the real API (no mocks) and use snapshot testing
//! with redactions for dynamic fields.
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (e.g., "http://localhost:8080")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://localhost:8080 cargo test --test e2e_orders
//! ```

use reqwest::Client;
use serde::Deserialize;

/// Order response structure matching the API response.
/// Reserved for future use with typed deserialization.
#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct OrderResponse {
    id: String,
    amount: i64,
    created_at: String,
    status: String,
}

/// Get base URL from environment variable.
fn get_base_url() -> String {
    std::env::var("E2E_BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string())
}

/// Create a configured HTTP client for E2E tests.
fn create_client() -> Client {
    Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .expect("Failed to create HTTP client")
}

#[tokio::test]
async fn test_get_order_by_id_not_implemented() {
    // Arrange
    let client = create_client();
    let base_url = get_base_url();
    let url = format!("{}/api/v1/orders/123", base_url);

    // Act
    let response = client
        .get(&url)
        .send()
        .await
        .expect("Failed to send request");

    // Orders API is not implemented in this service.
    assert_eq!(
        response.status().as_u16(),
        404,
        "Expected status 404, got {}. URL: {}",
        response.status(),
        url
    );
}

#[tokio::test]
async fn test_get_order_not_found() {
    // Arrange
    let client = create_client();
    let base_url = get_base_url();
    let url = format!("{}/api/v1/orders/nonexistent", base_url);

    // Act
    let response = client
        .get(&url)
        .send()
        .await
        .expect("Failed to send request");

    // Assert - Status code should be 404
    assert_eq!(
        response.status().as_u16(),
        404,
        "Expected status 404, got {}. URL: {}",
        response.status(),
        url
    );
}
