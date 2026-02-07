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

use insta::internals::Content;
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
async fn test_get_order_by_id() {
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

    // Assert - Status code
    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected status 200, got {}. URL: {}",
        response.status(),
        url
    );

    // Parse response body
    let body: serde_json::Value = response
        .json()
        .await
        .expect("Failed to parse response as JSON");

    // Assert - Snapshot with redactions for dynamic fields
    let mut settings = insta::Settings::clone_current();

    // Redact UUID field (id)
    settings.add_redaction(".id", insta::dynamic_redaction(|value, _path| {
        if let Some(s) = value.as_str() {
            // Validate UUID format
            if uuid::Uuid::parse_str(s).is_ok() {
                return Content::String("[UUID]".to_string());
            }
        }
        Content::String("[INVALID_UUID]".to_string())
    }));

    // Redact RFC3339 timestamp field (created_at)
    settings.add_redaction(".created_at", insta::dynamic_redaction(|value, _path| {
        if let Some(s) = value.as_str() {
            // Validate RFC3339 format
            if chrono::DateTime::parse_from_rfc3339(s).is_ok() {
                return Content::String("[TIMESTAMP]".to_string());
            }
        }
        Content::String("[INVALID_TIMESTAMP]".to_string())
    }));

    settings.bind(|| {
        insta::assert_json_snapshot!("order_response", body);
    });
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
