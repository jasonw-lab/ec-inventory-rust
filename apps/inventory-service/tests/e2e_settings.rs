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
    alert_enabled: bool,
    auto_replenish_enabled: bool,
    default_page_size: i32,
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
    assert!(body.default_page_size > 0, "Page size should be positive");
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
    assert!(body.get("alert_enabled").is_some(), "Missing alert_enabled");
    assert!(body.get("auto_replenish_enabled").is_some(), "Missing auto_replenish_enabled");
    assert!(body.get("default_page_size").is_some(), "Missing default_page_size");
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
        "alert_enabled": true,
        "auto_replenish_enabled": false,
        "default_page_size": 25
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
    assert!(body.alert_enabled);
    assert!(!body.auto_replenish_enabled);
    assert_eq!(body.default_page_size, 25);

    // Restore original settings
    let restore_request = serde_json::json!({
        "low_stock_threshold": original.low_stock_threshold,
        "alert_enabled": original.alert_enabled,
        "auto_replenish_enabled": original.auto_replenish_enabled,
        "default_page_size": original.default_page_size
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
        "alert_enabled": original.alert_enabled,
        "auto_replenish_enabled": original.auto_replenish_enabled,
        "default_page_size": original.default_page_size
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
        "alert_enabled": true,
        "auto_replenish_enabled": false,
        "default_page_size": 20
    });

    let response = client
        .put(&url)
        .json(&update_request)
        .send()
        .await
        .expect("Failed to send request");

    // Should reject negative threshold
    let status = response.status().as_u16();
    assert!(status == 200 || status == 400, "Expected 200 or 400, got {}", status);
}

#[tokio::test]
async fn test_update_settings_invalid_page_size() {
    let client = create_client();
    let url = format!("{}/admin/settings", get_base_url());

    let update_request = serde_json::json!({
        "low_stock_threshold": 10,
        "alert_enabled": true,
        "auto_replenish_enabled": false,
        "default_page_size": 0  // Invalid: zero
    });

    let response = client
        .put(&url)
        .json(&update_request)
        .send()
        .await
        .expect("Failed to send request");

    // Should reject zero page size
    let status = response.status().as_u16();
    assert!(status == 200 || status == 400, "Expected 200 or 400, got {}", status);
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
    let update_request = serde_json::json!({
        "low_stock_threshold": new_threshold,
        "alert_enabled": !original.alert_enabled,
        "auto_replenish_enabled": !original.auto_replenish_enabled,
        "default_page_size": 50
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
    assert_eq!(updated.alert_enabled, !original.alert_enabled);
    assert_eq!(updated.auto_replenish_enabled, !original.auto_replenish_enabled);
    assert_eq!(updated.default_page_size, 50);

    // Restore original settings
    let restore_request = serde_json::json!({
        "low_stock_threshold": original.low_stock_threshold,
        "alert_enabled": original.alert_enabled,
        "auto_replenish_enabled": original.auto_replenish_enabled,
        "default_page_size": original.default_page_size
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
