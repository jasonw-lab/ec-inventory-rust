//! E2E tests for Settings API (/admin/settings/*).
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (default: "http://127.0.0.1:3000")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://127.0.0.1:3000 cargo test --test e2e_settings -- --test-threads=1
//! ```

use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

// ============================================================================
// Response DTOs
// ============================================================================

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct SettingsResponse {
    low_stock_threshold: i32,
    idempotency_ttl_days: i32,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ErrorResponse {
    error: String,
    message: String,
}

// ============================================================================
// Test Utilities
// ============================================================================

fn get_base_url() -> String {
    std::env::var("E2E_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:3000".to_string())
}

fn create_client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("Failed to create HTTP client")
}

// ============================================================================
// GET /admin/settings Tests
// ============================================================================

#[tokio::test]
async fn test_get_settings_success() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    let response = client
        .get(&url)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: SettingsResponse = response.json().await.expect("Failed to parse JSON");

    // Verify response structure
    assert!(body.low_stock_threshold >= 0, "Threshold should be non-negative");
    assert!(body.idempotency_ttl_days > 0, "TTL should be positive");
}

#[tokio::test]
async fn test_get_settings_response_fields() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    let response = client
        .get(&url)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify all expected fields exist
    assert!(body.get("low_stock_threshold").is_some(), "Missing low_stock_threshold");
    assert!(body.get("idempotency_ttl_days").is_some(), "Missing idempotency_ttl_days");
}

// ============================================================================
// PUT /admin/settings Tests
// ============================================================================

#[tokio::test]
async fn test_update_settings_success() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    // First, get current settings
    let get_response = client
        .get(&url)
        .send()
        .await
        .expect("Failed to send GET request");

    let original: SettingsResponse = get_response.json().await.expect("Failed to parse JSON");

    // Update settings
    let update_request = serde_json::json!({
        "low_stock_threshold": 15,
        "idempotency_ttl_days": 14
    });

    let response = client
        .put(&url)
        .json(&update_request)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: SettingsResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.low_stock_threshold, 15);
    assert_eq!(body.idempotency_ttl_days, 14);

    // Restore original settings
    let restore_request = serde_json::json!({
        "low_stock_threshold": original.low_stock_threshold,
        "idempotency_ttl_days": original.idempotency_ttl_days
    });

    let _ = client
        .put(&url)
        .json(&restore_request)
        .send()
        .await;
}

#[tokio::test]
async fn test_update_settings_partial() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    // Get current settings first
    let get_response = client
        .get(&url)
        .send()
        .await
        .expect("Failed to send GET request");

    let original: SettingsResponse = get_response.json().await.expect("Failed to parse JSON");

    // Update only some fields
    let update_request = serde_json::json!({
        "low_stock_threshold": 20
    });

    let response = client
        .put(&url)
        .json(&update_request)
        .send()
        .await
        .expect("Failed to send request");

    // Should either succeed with partial update or require all fields
    let status = response.status().as_u16();
    assert!(status == 200 || status == 400, "Expected 200 or 400, got {}", status);

    // Restore original settings
    let restore_request = serde_json::json!({
        "low_stock_threshold": original.low_stock_threshold,
        "idempotency_ttl_days": original.idempotency_ttl_days
    });

    let _ = client
        .put(&url)
        .json(&restore_request)
        .send()
        .await;
}

#[tokio::test]
async fn test_update_settings_invalid_threshold() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    let update_request = serde_json::json!({
        "low_stock_threshold": -1,  // Invalid: negative
        "idempotency_ttl_days": 7
    });

    let response = client
        .put(&url)
        .json(&update_request)
        .send()
        .await
        .expect("Failed to send request");

    // Should reject negative threshold
    let status = response.status().as_u16();
    assert!(status == 400 || status == 422, "Expected 400 or 422, got {}", status);
}

#[tokio::test]
async fn test_update_settings_invalid_ttl_days() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    let update_request = serde_json::json!({
        "low_stock_threshold": 10,
        "idempotency_ttl_days": 0  // Invalid: zero
    });

    let response = client
        .put(&url)
        .json(&update_request)
        .send()
        .await
        .expect("Failed to send request");

    // Should reject zero TTL days
    let status = response.status().as_u16();
    assert!(status == 400 || status == 422, "Expected 400 or 422, got {}", status);
}

#[tokio::test]
async fn test_update_settings_persistence() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    // Get current settings
    let get_response = client
        .get(&url)
        .send()
        .await
        .expect("Failed to send GET request");

    let original: SettingsResponse = get_response.json().await.expect("Failed to parse JSON");

    // Update settings
    let new_threshold = 42;
    let new_ttl = 21;
    let update_request = serde_json::json!({
        "low_stock_threshold": new_threshold,
        "idempotency_ttl_days": new_ttl
    });

    let update_response = client
        .put(&url)
        .json(&update_request)
        .send()
        .await
        .expect("Failed to send PUT request");

    assert_eq!(update_response.status().as_u16(), 200);

    // Verify settings were persisted by fetching again
    let verify_response = client
        .get(&url)
        .send()
        .await
        .expect("Failed to send GET request");

    let updated: SettingsResponse = verify_response.json().await.expect("Failed to parse JSON");

    assert_eq!(updated.low_stock_threshold, new_threshold);
    assert_eq!(updated.idempotency_ttl_days, new_ttl);

    // Restore original settings
    let restore_request = serde_json::json!({
        "low_stock_threshold": original.low_stock_threshold,
        "idempotency_ttl_days": original.idempotency_ttl_days
    });

    let _ = client
        .put(&url)
        .json(&restore_request)
        .send()
        .await;
}

#[tokio::test]
async fn test_update_settings_empty_body() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    let response = client
        .put(&url)
        .header("Content-Type", "application/json")
        .body("{}")
        .send()
        .await
        .expect("Failed to send request");

    // Empty body should be handled appropriately
    let status = response.status().as_u16();
    assert!(status == 200 || status == 400, "Expected 200 or 400, got {}", status);
}

#[tokio::test]
async fn test_update_settings_wrong_content_type() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    let response = client
        .put(&url)
        .header("Content-Type", "text/plain")
        .body("not json")
        .send()
        .await
        .expect("Failed to send request");

    // Should reject non-JSON content
    let status = response.status().as_u16();
    assert!(
        status == 400 || status == 415 || status == 422,
        "Expected 400, 415, or 422, got {}",
        status
    );
}
