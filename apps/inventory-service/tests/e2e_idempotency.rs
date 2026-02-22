//! E2E tests for Idempotency Records API (/admin/idempotency-records/*).
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (default: "http://127.0.0.1:8080")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://127.0.0.1:8080 cargo test --test e2e_idempotency -- --test-threads=1
//! ```

use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

// ============================================================================
// Response DTOs
// ============================================================================

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct IdempotencyListResponse {
    records: Vec<IdempotencyRecordDto>,
    pagination: PaginationInfo,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct IdempotencyRecordDto {
    operation_id: String,
    sku_id: u64,
    operation_type: String,
    quantity: i32,
    target_operation_id: Option<String>,
    status: String,
    error_code: Option<String>,
    error_message: Option<String>,
    seen_count: u64,
    created_at: String,
    last_seen_at: String,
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
struct ErrorDetails {
    code: String,
    message: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ErrorResponse {
    error: ErrorDetails,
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

// ============================================================================
// GET /admin/idempotency-records Tests
// ============================================================================

#[tokio::test]
async fn test_list_idempotency_records_success() {
    let client = create_client();
    let url = format!("{}/admin/idempotency-records", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify structure
    assert!(body.get("records").is_some(), "Missing records field");
    assert!(body.get("pagination").is_some(), "Missing pagination field");
}

#[tokio::test]
async fn test_list_idempotency_records_with_pagination() {
    let client = create_client();
    let url = format!("{}/admin/idempotency-records?page=1&per_page=5", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: IdempotencyListResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.pagination.page, 1);
    assert_eq!(body.pagination.per_page, 5);
    assert!(body.records.len() <= 5, "Expected at most 5 records");
}

#[tokio::test]
async fn test_list_idempotency_records_with_status_filter() {
    let client = create_client();
    let url = format!("{}/admin/idempotency-records?status=APPLIED", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: IdempotencyListResponse = response.json().await.expect("Failed to parse JSON");

    // All records should have APPLIED status
    for record in &body.records {
        assert_eq!(
            record.status, "APPLIED",
            "All records should have APPLIED status"
        );
    }
}

#[tokio::test]
async fn test_list_idempotency_records_with_type_filter() {
    let client = create_client();
    let url = format!("{}/admin/idempotency-records?type=DECREASE", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: IdempotencyListResponse = response.json().await.expect("Failed to parse JSON");

    // All records should be DECREASE type
    for record in &body.records {
        assert_eq!(
            record.operation_type, "DECREASE",
            "All records should be DECREASE type"
        );
    }
}

#[tokio::test]
async fn test_list_idempotency_records_with_operation_id_exact() {
    let client = create_client();
    // First, get a list to find an existing operation_id
    let list_url = format!("{}/admin/idempotency-records?per_page=1", get_base_url());
    let list_response = client.get(&list_url).send().await.expect("Failed to send request");

    if list_response.status().as_u16() != 200 {
        return;
    }

    let list_body: IdempotencyListResponse = list_response.json().await.expect("Failed to parse JSON");

    if list_body.records.is_empty() {
        // No records to test with
        return;
    }

    let operation_id = &list_body.records[0].operation_id;

    // Now search for this exact operation_id
    let url = format!(
        "{}/admin/idempotency-records?operation_id={}",
        get_base_url(),
        operation_id
    );

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: IdempotencyListResponse = response.json().await.expect("Failed to parse JSON");

    // Should find exactly this record
    assert!(!body.records.is_empty(), "Should find the record");
    assert_eq!(&body.records[0].operation_id, operation_id);
}

#[tokio::test]
async fn test_list_idempotency_records_with_prefix_search() {
    let client = create_client();
    let url = format!("{}/admin/idempotency-records?operation_id=ord-&prefix=true", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: IdempotencyListResponse = response.json().await.expect("Failed to parse JSON");

    // All records should have operation_id starting with the prefix
    for record in &body.records {
        assert!(
            record.operation_id.starts_with("ord-"),
            "operation_id '{}' should start with 'ord-'",
            record.operation_id
        );
    }
}

// ============================================================================
// GET /admin/idempotency-records/{operation_id} Tests
// ============================================================================

#[tokio::test]
async fn test_get_idempotency_record_success() {
    let client = create_client();

    // First, get a list to find an existing operation_id
    let list_url = format!("{}/admin/idempotency-records?per_page=1", get_base_url());
    let list_response = client.get(&list_url).send().await.expect("Failed to send request");

    if list_response.status().as_u16() != 200 {
        return;
    }

    let list_body: IdempotencyListResponse = list_response.json().await.expect("Failed to parse JSON");

    if list_body.records.is_empty() {
        return;
    }

    let operation_id = &list_body.records[0].operation_id;

    // Get the specific record
    let url = format!("{}/admin/idempotency-records/{}", get_base_url(), operation_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: IdempotencyRecordDto = response.json().await.expect("Failed to parse JSON");

    assert_eq!(&body.operation_id, operation_id);
}

#[tokio::test]
async fn test_get_idempotency_record_not_found() {
    let client = create_client();
    let url = format!(
        "{}/admin/idempotency-records/non-existent-operation-id-12345",
        get_base_url()
    );

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        404,
        "Expected 404, got {}",
        response.status()
    );

    let body: ErrorResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.error.code, "NOT_FOUND");
}

#[tokio::test]
async fn test_get_idempotency_record_invalid_id() {
    let client = create_client();
    // Invalid operation_id (contains special characters)
    let url = format!(
        "{}/admin/idempotency-records/invalid@id!",
        get_base_url()
    );

    let response = client.get(&url).send().await.expect("Failed to send request");

    // Should return 400 (validation error) or 404 (not found)
    let status = response.status().as_u16();
    assert!(
        status == 400 || status == 404,
        "Expected 400 or 404, got {}",
        status
    );
}

#[tokio::test]
async fn test_idempotency_record_structure() {
    let client = create_client();
    let list_url = format!("{}/admin/idempotency-records?per_page=1", get_base_url());

    let response = client.get(&list_url).send().await.expect("Failed to send request");

    if response.status().as_u16() != 200 {
        return;
    }

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    let records = body.get("records").and_then(|r| r.as_array());
    if let Some(records) = records {
        if let Some(record) = records.first() {
            // Verify required fields
            assert!(record.get("operation_id").is_some(), "Missing operation_id");
            assert!(record.get("sku_id").is_some(), "Missing sku_id");
            assert!(record.get("operation_type").is_some(), "Missing operation_type");
            assert!(record.get("quantity").is_some(), "Missing quantity");
            assert!(record.get("status").is_some(), "Missing status");
            assert!(record.get("seen_count").is_some(), "Missing seen_count");
            assert!(record.get("created_at").is_some(), "Missing created_at");
            assert!(record.get("last_seen_at").is_some(), "Missing last_seen_at");
        }
    }
}
