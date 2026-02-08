//! E2E tests for Ledger API (/admin/ledger/*).
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (default: "http://127.0.0.1:3000")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://127.0.0.1:3000 cargo test --test e2e_ledger -- --test-threads=1
//! ```

use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

// ============================================================================
// Response DTOs
// ============================================================================

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct LedgerListResponse {
    entries: Vec<LedgerEntry>,
    pagination: PaginationInfo,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct LedgerEntry {
    id: u64,
    operation_id: String,
    target_operation_id: Option<String>,
    sku_id: u64,
    operation_type: String,
    change_amount: i32,
    before_quantity: i32,
    after_quantity: i32,
    reason: Option<String>,
    created_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct PaginationInfo {
    page: u32,
    per_page: u32,
    total_items: u64,
    total_pages: u32,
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
// GET /admin/ledger Tests
// ============================================================================

#[tokio::test]
async fn test_list_ledger_success() {
    let client = create_client();
    let url = format!("{}/admin/ledger", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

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
async fn test_list_ledger_with_pagination() {
    let client = create_client();
    let url = format!("{}/admin/ledger?page=1&per_page=5", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: LedgerListResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.pagination.page, 1);
    assert_eq!(body.pagination.per_page, 5);
    assert!(body.entries.len() <= 5, "Expected at most 5 entries");
}

#[tokio::test]
async fn test_list_ledger_with_sku_filter() {
    let client = create_client();
    let sku_id = 1001;
    let url = format!("{}/admin/ledger?sku_id={}", get_base_url(), sku_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: LedgerListResponse = response.json().await.expect("Failed to parse JSON");

    // All entries should have the specified SKU
    for entry in &body.entries {
        assert_eq!(entry.sku_id, sku_id, "All entries should have sku_id {}", sku_id);
    }
}

#[tokio::test]
async fn test_list_ledger_with_operation_type_filter() {
    let client = create_client();
    let url = format!("{}/admin/ledger?operation_type=DECREASE", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: LedgerListResponse = response.json().await.expect("Failed to parse JSON");

    // All entries should be DECREASE operations
    for entry in &body.entries {
        assert_eq!(
            entry.operation_type, "DECREASE",
            "All entries should be DECREASE operations"
        );
    }
}

#[tokio::test]
async fn test_list_ledger_with_date_range() {
    let client = create_client();
    let url = format!(
        "{}/admin/ledger?start_date=2020-01-01T00:00:00Z&end_date=2030-12-31T23:59:59Z",
        get_base_url()
    );

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );
}

#[tokio::test]
async fn test_list_ledger_with_operation_id_prefix() {
    let client = create_client();
    let url = format!("{}/admin/ledger?operation_id=ord-", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: LedgerListResponse = response.json().await.expect("Failed to parse JSON");

    // All entries should have operation_id starting with the prefix
    for entry in &body.entries {
        assert!(
            entry.operation_id.starts_with("ord-"),
            "operation_id should start with 'ord-'"
        );
    }
}

// ============================================================================
// GET /admin/ledger/export Tests
// ============================================================================

#[tokio::test]
async fn test_export_ledger_csv() {
    let client = create_client();
    let url = format!("{}/admin/ledger/export", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    // Verify Content-Type is CSV
    let content_type = response.headers().get("content-type");
    assert!(
        content_type.is_some(),
        "Missing content-type header"
    );
    let content_type_str = content_type.unwrap().to_str().unwrap();
    assert!(
        content_type_str.contains("text/csv"),
        "Expected text/csv, got {}",
        content_type_str
    );

    // Verify Content-Disposition
    let content_disposition = response.headers().get("content-disposition");
    assert!(
        content_disposition.is_some(),
        "Missing content-disposition header"
    );
    let cd_str = content_disposition.unwrap().to_str().unwrap();
    assert!(
        cd_str.contains("attachment"),
        "Expected attachment disposition"
    );

    // Verify CSV content has header
    let body = response.text().await.expect("Failed to get body");
    assert!(
        body.starts_with("id,operation_id,"),
        "CSV should start with header row"
    );
}

#[tokio::test]
async fn test_export_ledger_with_filter() {
    let client = create_client();
    let sku_id = 1001;
    let url = format!("{}/admin/ledger/export?sku_id={}", get_base_url(), sku_id);

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body = response.text().await.expect("Failed to get body");

    // Should have header row
    let lines: Vec<&str> = body.lines().collect();
    assert!(!lines.is_empty(), "CSV should have at least header row");

    // If there are data rows, verify SKU ID
    for line in lines.iter().skip(1) {
        if !line.is_empty() {
            // CSV format: id,operation_id,target_operation_id,sku_id,...
            let fields: Vec<&str> = line.split(',').collect();
            if fields.len() > 3 {
                let csv_sku_id: u64 = fields[3].parse().unwrap_or(0);
                assert_eq!(csv_sku_id, sku_id, "Filtered SKU ID should match");
            }
        }
    }
}
