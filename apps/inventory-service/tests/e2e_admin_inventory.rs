//! E2E tests for Admin Inventory API (/admin/inventory/*).
//!
//! These tests call the real API (no mocks) and use snapshot testing
//! with redactions for dynamic fields.
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (default: "http://127.0.0.1:3000")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://127.0.0.1:3000 cargo test --test e2e_admin_inventory -- --test-threads=1
//! ```

use insta::internals::Content;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

// ============================================================================
// Request/Response DTOs
// ============================================================================

#[derive(Debug, Serialize)]
struct AdjustmentRequest {
    adjustment_type: String,
    quantity: i32,
    reason: String,
    last_updated_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct InventoryListResponse {
    items: Vec<InventoryListItem>,
    pagination: PaginationInfo,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct InventoryListItem {
    sku_id: u64,
    quantity: i32,
    status: String,
    created_at: String,
    last_updated_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct PaginationInfo {
    page: u32,
    per_page: u32,
    total_items: u64,
    total_pages: u32,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct InventoryDetailResponse {
    sku_id: u64,
    quantity: i32,
    status: String,
    created_at: String,
    last_updated_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct AdjustmentResponse {
    operation_id: String,
    sku_id: u64,
    adjustment_type: String,
    quantity: i32,
    before_quantity: i32,
    after_quantity: i32,
    reason: String,
    adjusted_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct HistoryListResponse {
    entries: Vec<HistoryEntry>,
    pagination: PaginationInfo,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct HistoryEntry {
    id: u64,
    operation_id: String,
    target_operation_id: Option<String>,
    operation_type: String,
    change_amount: i32,
    before_quantity: i32,
    after_quantity: i32,
    reason: Option<String>,
    created_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ErrorResponse {
    code: String,
    message: String,
    details: Option<serde_json::Value>,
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

fn create_timestamp_redaction() -> insta::Settings {
    let mut settings = insta::Settings::clone_current();

    // Redact RFC3339 timestamps
    settings.add_redaction(".last_updated_at", insta::dynamic_redaction(|value, _| {
        if let Some(s) = value.as_str() {
            if chrono::DateTime::parse_from_rfc3339(s).is_ok() {
                return Content::String("[TIMESTAMP]".to_string());
            }
        }
        Content::String("[INVALID_TIMESTAMP]".to_string())
    }));

    settings.add_redaction(".created_at", insta::dynamic_redaction(|value, _| {
        if let Some(s) = value.as_str() {
            if chrono::DateTime::parse_from_rfc3339(s).is_ok() {
                return Content::String("[TIMESTAMP]".to_string());
            }
        }
        Content::String("[INVALID_TIMESTAMP]".to_string())
    }));

    settings.add_redaction(".adjusted_at", insta::dynamic_redaction(|value, _| {
        if let Some(s) = value.as_str() {
            if chrono::DateTime::parse_from_rfc3339(s).is_ok() {
                return Content::String("[TIMESTAMP]".to_string());
            }
        }
        Content::String("[INVALID_TIMESTAMP]".to_string())
    }));

    settings
}

// ============================================================================
// GET /admin/inventory Tests
// ============================================================================

#[tokio::test]
async fn test_list_inventory_success() {
    let client = create_client();
    let url = format!("{}/admin/inventory", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify structure
    assert!(body.get("items").is_some(), "Missing items field");
    assert!(body.get("pagination").is_some(), "Missing pagination field");

    let pagination = body.get("pagination").unwrap();
    assert!(pagination.get("page").is_some(), "Missing page field");
    assert!(pagination.get("per_page").is_some(), "Missing per_page field");
    assert!(pagination.get("total_items").is_some(), "Missing total_items field");
    assert!(pagination.get("total_pages").is_some(), "Missing total_pages field");
}

#[tokio::test]
async fn test_list_inventory_with_pagination() {
    let client = create_client();
    let url = format!("{}/admin/inventory?page=1&per_page=5", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: InventoryListResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.pagination.page, 1);
    assert_eq!(body.pagination.per_page, 5);
    assert!(body.items.len() <= 5, "Expected at most 5 items");
}

#[tokio::test]
async fn test_list_inventory_with_status_filter() {
    let client = create_client();
    let url = format!("{}/admin/inventory?status=normal", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: InventoryListResponse = response.json().await.expect("Failed to parse JSON");

    // All items should have "normal" status
    for item in &body.items {
        assert_eq!(item.status, "normal", "Expected all items to have 'normal' status");
    }
}

#[tokio::test]
async fn test_list_inventory_with_sort() {
    let client = create_client();
    let url = format!("{}/admin/inventory?sort=quantity_asc", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: InventoryListResponse = response.json().await.expect("Failed to parse JSON");

    // Verify items are sorted by quantity ascending
    let quantities: Vec<i32> = body.items.iter().map(|i| i.quantity).collect();
    let mut sorted_quantities = quantities.clone();
    sorted_quantities.sort();
    assert_eq!(quantities, sorted_quantities, "Items should be sorted by quantity ascending");
}

// ============================================================================
// GET /admin/inventory/{sku_id} Tests
// ============================================================================

#[tokio::test]
async fn test_get_inventory_detail_success() {
    let client = create_client();
    let sku_id = 1001; // Assuming this SKU exists
    let url = format!("{}/admin/inventory/{}", get_base_url(), sku_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify structure
    assert!(body.get("sku_id").is_some(), "Missing sku_id field");
    assert!(body.get("quantity").is_some(), "Missing quantity field");
    assert!(body.get("status").is_some(), "Missing status field");
    assert!(body.get("created_at").is_some(), "Missing created_at field");
    assert!(body.get("last_updated_at").is_some(), "Missing last_updated_at field");

    // Snapshot with timestamp redaction
    let settings = create_timestamp_redaction();
    settings.bind(|| {
        insta::assert_json_snapshot!("admin_get_inventory_detail_success", body);
    });
}

#[tokio::test]
async fn test_get_inventory_detail_not_found() {
    let client = create_client();
    let sku_id = 999999999; // Non-existent SKU
    let url = format!("{}/admin/inventory/{}", get_base_url(), sku_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        404,
        "Expected 404, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    insta::assert_json_snapshot!("admin_get_inventory_detail_not_found", body);
}

// ============================================================================
// POST /admin/inventory/{sku_id}/adjustments Tests
// ============================================================================

#[tokio::test]
async fn test_create_adjustment_increase_success() {
    let client = create_client();
    let sku_id = 1001;

    // First, get current inventory to get last_updated_at
    let detail_url = format!("{}/admin/inventory/{}", get_base_url(), sku_id);
    let detail_response = client.get(&detail_url).send().await.expect("Failed to get detail");

    if detail_response.status().as_u16() != 200 {
        // SKU doesn't exist, skip test
        return;
    }

    let detail: InventoryDetailResponse = detail_response.json().await.expect("Failed to parse detail");

    // Create adjustment
    let url = format!("{}/admin/inventory/{}/adjustments", get_base_url(), sku_id);
    let request = AdjustmentRequest {
        adjustment_type: "increase".to_string(),
        quantity: 10,
        reason: "E2E test adjustment".to_string(),
        last_updated_at: detail.last_updated_at,
    };

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        201,
        "Expected 201, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify structure
    assert!(body.get("operation_id").is_some(), "Missing operation_id field");
    assert_eq!(body.get("sku_id").and_then(|v| v.as_u64()), Some(sku_id));
    assert_eq!(body.get("adjustment_type").and_then(|v| v.as_str()), Some("increase"));
    assert_eq!(body.get("quantity").and_then(|v| v.as_i64()), Some(10));

    // Verify operation_id starts with "adj-"
    let op_id = body.get("operation_id").and_then(|v| v.as_str()).unwrap();
    assert!(op_id.starts_with("adj-"), "operation_id should start with 'adj-'");
}

#[tokio::test]
async fn test_create_adjustment_decrease_success() {
    let client = create_client();
    let sku_id = 1001;

    // First, get current inventory to get last_updated_at
    let detail_url = format!("{}/admin/inventory/{}", get_base_url(), sku_id);
    let detail_response = client.get(&detail_url).send().await.expect("Failed to get detail");

    if detail_response.status().as_u16() != 200 {
        return;
    }

    let detail: InventoryDetailResponse = detail_response.json().await.expect("Failed to parse detail");

    if detail.quantity < 1 {
        // Not enough stock, skip test
        return;
    }

    // Create adjustment
    let url = format!("{}/admin/inventory/{}/adjustments", get_base_url(), sku_id);
    let request = AdjustmentRequest {
        adjustment_type: "decrease".to_string(),
        quantity: 1,
        reason: "E2E test decrease adjustment".to_string(),
        last_updated_at: detail.last_updated_at,
    };

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        201,
        "Expected 201, got {}",
        response.status()
    );

    let body: AdjustmentResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.adjustment_type, "decrease");
    assert_eq!(body.after_quantity, body.before_quantity - 1);
}

#[tokio::test]
async fn test_create_adjustment_concurrency_conflict() {
    let client = create_client();
    let sku_id = 1001;

    // Use an old timestamp to trigger concurrency conflict
    let url = format!("{}/admin/inventory/{}/adjustments", get_base_url(), sku_id);
    let request = AdjustmentRequest {
        adjustment_type: "increase".to_string(),
        quantity: 1,
        reason: "E2E test concurrency check".to_string(),
        last_updated_at: "2020-01-01T00:00:00Z".to_string(),
    };

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    // Should return 409 Conflict
    assert_eq!(
        response.status().as_u16(),
        409,
        "Expected 409 for concurrency conflict, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert_eq!(
        body.get("code").and_then(|v| v.as_str()),
        Some("CONCURRENCY_CONFLICT")
    );
}

#[tokio::test]
async fn test_create_adjustment_validation_error() {
    let client = create_client();
    let sku_id = 1001;
    let url = format!("{}/admin/inventory/{}/adjustments", get_base_url(), sku_id);

    // Invalid: quantity = 0
    let request = serde_json::json!({
        "adjustment_type": "increase",
        "quantity": 0,
        "reason": "test",
        "last_updated_at": "2026-01-01T00:00:00Z"
    });

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    let status = response.status().as_u16();
    assert!(
        status == 400 || status == 422,
        "Expected 400 or 422, got {}",
        status
    );
}

// ============================================================================
// GET /admin/inventory/{sku_id}/history Tests
// ============================================================================

#[tokio::test]
async fn test_get_history_success() {
    let client = create_client();
    let sku_id = 1001;
    let url = format!("{}/admin/inventory/{}/history", get_base_url(), sku_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    // Even if SKU doesn't exist, should return 200 with empty entries
    // If SKU exists, should have entries
    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify structure
    assert!(body.get("entries").is_some(), "Missing entries field");
    assert!(body.get("pagination").is_some(), "Missing pagination field");
}

#[tokio::test]
async fn test_get_history_with_pagination() {
    let client = create_client();
    let sku_id = 1001;
    let url = format!("{}/admin/inventory/{}/history?page=1&per_page=5", get_base_url(), sku_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: HistoryListResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.pagination.page, 1);
    assert_eq!(body.pagination.per_page, 5);
    assert!(body.entries.len() <= 5, "Expected at most 5 entries");
}

#[tokio::test]
async fn test_get_history_not_found_sku() {
    let client = create_client();
    let sku_id = 999999999; // Non-existent SKU
    let url = format!("{}/admin/inventory/{}/history", get_base_url(), sku_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    // Should still return 200 with empty entries (no entries for non-existent SKU)
    // OR could return 404 if we want to validate SKU existence
    let status = response.status().as_u16();
    assert!(
        status == 200 || status == 404,
        "Expected 200 or 404, got {}",
        status
    );
}
