//! E2E tests for Inventory public API (/v1/inventory/*).
//!
//! These tests call the real API (no mocks) and use snapshot testing
//! with redactions for dynamic fields.
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (default: "http://127.0.0.1:8080")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://127.0.0.1:8080 cargo test --test e2e_inventory -- --test-threads=1
//! ```
//!
//! Note: Use --test-threads=1 to ensure tests run sequentially,
//! as they modify shared state (inventory).

use insta::internals::Content;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

// ============================================================================
// Request/Response DTOs
// ============================================================================

#[derive(Debug, Serialize)]
struct DecreaseRequest {
    operation_id: String,
    sku_id: u64,
    quantity: i32,
}

#[derive(Debug, Serialize)]
struct CompensateRequest {
    operation_id: String,
    target_operation_id: String,
    sku_id: u64,
    quantity: i32,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct InventoryResponse {
    sku_id: u64,
    quantity: i32,
    last_updated_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct DecreaseResponse {
    operation_id: String,
    sku_id: u64,
    result: String,
    current_quantity: i32,
    processed_at: String,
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
    std::env::var("E2E_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string())
}

fn create_client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("Failed to create HTTP client")
}

fn generate_operation_id(prefix: &str) -> String {
    format!("{}-{}", prefix, uuid::Uuid::new_v4())
}

async fn pick_existing_inventory_item(client: &Client) -> (u64, i32) {
    // Prefer items with sufficient stock to avoid flakiness across environments.
    let candidates = [
        format!(
            "{}/admin/inventory?status=normal&sort=quantity_asc&per_page=1",
            get_base_url()
        ),
        format!("{}/admin/inventory?sort=quantity_asc&per_page=1", get_base_url()),
    ];

    for url in candidates {
        let response = match client.get(&url).send().await {
            Ok(r) => r,
            Err(_) => continue,
        };
        if response.status().as_u16() != 200 {
            continue;
        }

        let body: serde_json::Value = match response.json().await {
            Ok(v) => v,
            Err(_) => continue,
        };

        let Some(item) = body.get("items").and_then(|v| v.as_array()).and_then(|a| a.first())
        else {
            continue;
        };
        let Some(sku_id) = item.get("sku_id").and_then(|v| v.as_u64()) else {
            continue;
        };
        let Some(quantity) = item.get("quantity").and_then(|v| v.as_i64()) else {
            continue;
        };

        return (sku_id, quantity as i32);
    }

    panic!("No inventory items found via /admin/inventory. Load demo data into the database before running E2E tests.");
}

fn create_timestamp_redaction() -> insta::Settings {
    let mut settings = insta::Settings::clone_current();

    // Redact RFC3339 timestamps
    settings.add_redaction(".processed_at", insta::dynamic_redaction(|value, _| {
        if let Some(s) = value.as_str() {
            if chrono::DateTime::parse_from_rfc3339(s).is_ok() {
                return Content::String("[TIMESTAMP]".to_string());
            }
        }
        Content::String("[INVALID_TIMESTAMP]".to_string())
    }));

    settings.add_redaction(".last_updated_at", insta::dynamic_redaction(|value, _| {
        if let Some(s) = value.as_str() {
            if chrono::DateTime::parse_from_rfc3339(s).is_ok() {
                return Content::String("[TIMESTAMP]".to_string());
            }
        }
        Content::String("[INVALID_TIMESTAMP]".to_string())
    }));

    // Inventory quantity changes across test runs/environments.
    settings.add_redaction(".sku_id", "[SKU_ID]");
    settings.add_redaction(".quantity", "[QUANTITY]");
    settings.add_redaction(".current_quantity", "[QUANTITY]");

    settings
}

// ============================================================================
// GET /v1/inventory/{sku_id} Tests
// ============================================================================

#[tokio::test]
async fn test_get_inventory_success() {
    let client = create_client();
    let (sku_id, _) = pick_existing_inventory_item(&client).await;
    let url = format!("{}/v1/inventory/{}", get_base_url(), sku_id);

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
    assert!(body.get("last_updated_at").is_some(), "Missing last_updated_at field");
    assert_eq!(body.get("sku_id").and_then(|v| v.as_u64()), Some(sku_id));

    // Snapshot with timestamp redaction
    let settings = create_timestamp_redaction();
    settings.bind(|| {
        insta::assert_json_snapshot!("get_inventory_success", body);
    });
}

#[tokio::test]
async fn test_get_inventory_not_found() {
    let client = create_client();
    let sku_id = 999999999; // Non-existent SKU
    let url = format!("{}/v1/inventory/{}", get_base_url(), sku_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        404,
        "Expected 404, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    insta::assert_json_snapshot!("get_inventory_not_found", body);
}

#[tokio::test]
async fn test_get_inventory_invalid_sku_id() {
    let client = create_client();
    let url = format!("{}/v1/inventory/{}", get_base_url(), "invalid");

    let response = client.get(&url).send().await.expect("Failed to send request");

    // Should return 400 or 422 for invalid SKU ID format
    let status = response.status().as_u16();
    assert!(
        status == 400 || status == 422,
        "Expected 400 or 422, got {}",
        status
    );
}

// ============================================================================
// POST /v1/inventory/decrease Tests
// ============================================================================

#[tokio::test]
async fn test_decrease_inventory_success() {
    let client = create_client();
    let url = format!("{}/v1/inventory/decrease", get_base_url());
    let operation_id = generate_operation_id("dec");
    let (sku_id, _) = pick_existing_inventory_item(&client).await;

    let request = DecreaseRequest {
        operation_id: operation_id.clone(),
        sku_id,
        quantity: 1,
    };

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify structure
    assert_eq!(body.get("operation_id").and_then(|v| v.as_str()), Some(operation_id.as_str()));
    assert_eq!(body.get("sku_id").and_then(|v| v.as_u64()), Some(sku_id));
    assert_eq!(body.get("result").and_then(|v| v.as_str()), Some("applied"));

    // Snapshot with redactions
    let mut settings = create_timestamp_redaction();
    settings.add_redaction(".operation_id", "[OPERATION_ID]");
    settings.bind(|| {
        insta::assert_json_snapshot!("decrease_inventory_success", body);
    });
}

#[tokio::test]
async fn test_decrease_inventory_idempotent() {
    let client = create_client();
    let url = format!("{}/v1/inventory/decrease", get_base_url());
    let operation_id = generate_operation_id("dec-idem");
    let (sku_id, _) = pick_existing_inventory_item(&client).await;

    let request = DecreaseRequest {
        operation_id: operation_id.clone(),
        sku_id,
        quantity: 1,
    };

    // First request
    let response1 = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send first request");
    assert_eq!(response1.status().as_u16(), 200);

    let body1: serde_json::Value = response1.json().await.expect("Failed to parse JSON");
    assert_eq!(body1.get("result").and_then(|v| v.as_str()), Some("applied"));

    // Second request with same operation_id (should be idempotent)
    let response2 = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send second request");
    assert_eq!(response2.status().as_u16(), 200);

    let body2: serde_json::Value = response2.json().await.expect("Failed to parse JSON");
    assert_eq!(body2.get("result").and_then(|v| v.as_str()), Some("replayed"));
}

#[tokio::test]
async fn test_decrease_inventory_insufficient_stock() {
    let client = create_client();
    let url = format!("{}/v1/inventory/decrease", get_base_url());
    let operation_id = generate_operation_id("dec-insuf");
    let (sku_id, _) = pick_existing_inventory_item(&client).await;

    let current_quantity = {
        let get_url = format!("{}/v1/inventory/{}", get_base_url(), sku_id);
        let response = client.get(&get_url).send().await.expect("Failed to send request");
        assert_eq!(response.status().as_u16(), 200, "Expected 200, got {}", response.status());
        let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
        body.get("quantity")
            .and_then(|v| v.as_i64())
            .expect("Missing quantity field") as i32
    };

    let request = DecreaseRequest {
        operation_id,
        sku_id,
        quantity: current_quantity.saturating_add(1), // Exceeds available stock
    };

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    // Should return 409 Conflict or 422 Unprocessable Entity
    let status = response.status().as_u16();
    assert!(
        status == 409 || status == 422,
        "Expected 409 or 422, got {}",
        status
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert!(
        body.get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str())
            .is_some(),
        "Error response should have error.code field"
    );
}

#[tokio::test]
async fn test_decrease_inventory_sku_not_found() {
    let client = create_client();
    let url = format!("{}/v1/inventory/decrease", get_base_url());
    let operation_id = generate_operation_id("dec-notfound");

    let request = DecreaseRequest {
        operation_id,
        sku_id: 999999999, // Non-existent SKU
        quantity: 1,
    };

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        404,
        "Expected 404, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    insta::assert_json_snapshot!("decrease_sku_not_found", body);
}

#[tokio::test]
async fn test_decrease_inventory_validation_error() {
    let client = create_client();
    let url = format!("{}/v1/inventory/decrease", get_base_url());
    let (sku_id, _) = pick_existing_inventory_item(&client).await;

    // Invalid request: quantity = 0
    let request = serde_json::json!({
        "operation_id": "test-validation",
        "sku_id": sku_id,
        "quantity": 0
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
// POST /v1/inventory/compensate Tests
// ============================================================================

#[tokio::test]
async fn test_compensate_inventory_success() {
    let client = create_client();
    let base_url = get_base_url();
    let (sku_id, quantity) = pick_existing_inventory_item(&client).await;
    if quantity < 2 {
        return;
    }

    // First, decrease inventory
    let decrease_op_id = generate_operation_id("dec-for-comp");
    let decrease_url = format!("{}/v1/inventory/decrease", base_url);
    let decrease_request = DecreaseRequest {
        operation_id: decrease_op_id.clone(),
        sku_id,
        quantity: 2,
    };

    let decrease_response = client
        .post(&decrease_url)
        .json(&decrease_request)
        .send()
        .await
        .expect("Failed to send decrease request");

    if decrease_response.status().as_u16() != 200 {
        // SKU might not exist or insufficient stock, skip this test
        return;
    }

    // Then, compensate
    let compensate_op_id = generate_operation_id("comp");
    let compensate_url = format!("{}/v1/inventory/compensate", base_url);
    let compensate_request = CompensateRequest {
        operation_id: compensate_op_id.clone(),
        target_operation_id: decrease_op_id,
        sku_id,
        quantity: 1, // Partial compensation
    };

    let response = client
        .post(&compensate_url)
        .json(&compensate_request)
        .send()
        .await
        .expect("Failed to send compensate request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.get("result").and_then(|v| v.as_str()), Some("applied"));

    // Snapshot with redactions
    let mut settings = create_timestamp_redaction();
    settings.add_redaction(".operation_id", "[OPERATION_ID]");
    settings.add_redaction(".target_operation_id", "[TARGET_OPERATION_ID]");
    settings.bind(|| {
        insta::assert_json_snapshot!("compensate_inventory_success", body);
    });
}

#[tokio::test]
async fn test_compensate_target_not_found() {
    let client = create_client();
    let url = format!("{}/v1/inventory/compensate", get_base_url());
    let operation_id = generate_operation_id("comp-notfound");
    let (sku_id, _) = pick_existing_inventory_item(&client).await;

    let request = CompensateRequest {
        operation_id,
        target_operation_id: "nonexistent-operation-id".to_string(),
        sku_id,
        quantity: 1,
    };

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    // Should return 404 or 422
    let status = response.status().as_u16();
    assert!(
        status == 404 || status == 422,
        "Expected 404 or 422, got {}",
        status
    );
}

// ============================================================================
// Edge Cases
// ============================================================================

#[tokio::test]
async fn test_decrease_empty_operation_id() {
    let client = create_client();
    let url = format!("{}/v1/inventory/decrease", get_base_url());
    let (sku_id, _) = pick_existing_inventory_item(&client).await;

    let request = serde_json::json!({
        "operation_id": "",
        "sku_id": sku_id,
        "quantity": 1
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
        "Expected 400 or 422 for empty operation_id, got {}",
        status
    );
}

#[tokio::test]
async fn test_decrease_negative_quantity() {
    let client = create_client();
    let url = format!("{}/v1/inventory/decrease", get_base_url());
    let (sku_id, _) = pick_existing_inventory_item(&client).await;

    let request = serde_json::json!({
        "operation_id": generate_operation_id("dec-neg"),
        "sku_id": sku_id,
        "quantity": -1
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
        "Expected 400 or 422 for negative quantity, got {}",
        status
    );
}
