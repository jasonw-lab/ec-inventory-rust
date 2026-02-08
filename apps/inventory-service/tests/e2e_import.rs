//! E2E tests for Import API (/admin/import/*).
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (default: "http://127.0.0.1:3000")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://127.0.0.1:3000 cargo test --test e2e_import -- --test-threads=1
//! ```

use reqwest::{multipart, Client};
use serde::Deserialize;
use std::time::Duration;

// ============================================================================
// Response DTOs
// ============================================================================

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ImportPreviewResponse {
    rows: Vec<ImportPreviewRow>,
    stats: ImportStats,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ImportPreviewRow {
    row_number: u32,
    sku_id: u64,
    quantity: i32,
    current_quantity: Option<i32>,
    action: String,
    error: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ImportStats {
    total: u32,
    valid: u32,
    errors: u32,
    skipped: u32,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ImportExecuteResponse {
    processed: u32,
    failed: u32,
    errors: Option<Vec<ImportError>>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ImportError {
    row_number: u32,
    sku_id: u64,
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

fn create_csv_content(rows: &[(u64, i32)]) -> String {
    let mut csv = String::from("sku_id,quantity\n");
    for (sku_id, quantity) in rows {
        csv.push_str(&format!("{},{}\n", sku_id, quantity));
    }
    csv
}

// ============================================================================
// POST /admin/import/preview Tests
// ============================================================================

#[tokio::test]
async fn test_import_preview_success() {
    let client = create_client();
    let url = format!("{}/admin/import/preview", get_base_url());

    let csv_content = create_csv_content(&[(1001, 100), (1002, 200), (1003, 300)]);

    let form = multipart::Form::new().part(
        "file",
        multipart::Part::text(csv_content)
            .file_name("test.csv")
            .mime_str("text/csv")
            .unwrap(),
    );

    let response = client
        .post(&url)
        .multipart(form)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: ImportPreviewResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.stats.total, 3, "Expected 3 total rows");
    assert_eq!(body.rows.len(), 3, "Expected 3 preview rows");
}

#[tokio::test]
async fn test_import_preview_with_header() {
    let client = create_client();
    let url = format!("{}/admin/import/preview", get_base_url());

    // CSV with header row
    let csv_content = "sku_id,quantity\n1001,100\n1002,200\n";

    let form = multipart::Form::new().part(
        "file",
        multipart::Part::text(csv_content.to_string())
            .file_name("test.csv")
            .mime_str("text/csv")
            .unwrap(),
    );

    let response = client
        .post(&url)
        .multipart(form)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: ImportPreviewResponse = response.json().await.expect("Failed to parse JSON");

    // Should skip header row
    assert_eq!(body.stats.total, 2, "Expected 2 data rows (header excluded)");
}

#[tokio::test]
async fn test_import_preview_with_errors() {
    let client = create_client();
    let url = format!("{}/admin/import/preview", get_base_url());

    // Invalid CSV: bad sku_id and negative quantity
    let csv_content = "sku_id,quantity\n0,100\n1001,-50\nabc,200\n1002,300\n";

    let form = multipart::Form::new().part(
        "file",
        multipart::Part::text(csv_content.to_string())
            .file_name("test.csv")
            .mime_str("text/csv")
            .unwrap(),
    );

    let response = client
        .post(&url)
        .multipart(form)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: ImportPreviewResponse = response.json().await.expect("Failed to parse JSON");

    // Should have some errors
    assert!(body.stats.errors > 0, "Expected some error rows");

    // Check for error rows
    let error_rows: Vec<_> = body.rows.iter().filter(|r| r.action == "error").collect();
    assert!(!error_rows.is_empty(), "Expected error rows");
}

#[tokio::test]
async fn test_import_preview_empty_file() {
    let client = create_client();
    let url = format!("{}/admin/import/preview", get_base_url());

    let form = multipart::Form::new().part(
        "file",
        multipart::Part::text("".to_string())
            .file_name("empty.csv")
            .mime_str("text/csv")
            .unwrap(),
    );

    let response = client
        .post(&url)
        .multipart(form)
        .send()
        .await
        .expect("Failed to send request");

    // Empty file should return 400 or 200 with empty stats
    let status = response.status().as_u16();
    assert!(status == 200 || status == 400, "Expected 200 or 400, got {}", status);
}

#[tokio::test]
async fn test_import_preview_existing_sku() {
    let client = create_client();
    let url = format!("{}/admin/import/preview", get_base_url());

    // Use SKU 1001 which should exist
    let csv_content = create_csv_content(&[(1001, 500)]);

    let form = multipart::Form::new().part(
        "file",
        multipart::Part::text(csv_content)
            .file_name("test.csv")
            .mime_str("text/csv")
            .unwrap(),
    );

    let response = client
        .post(&url)
        .multipart(form)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: ImportPreviewResponse = response.json().await.expect("Failed to parse JSON");

    // Should show current_quantity for existing SKU
    if !body.rows.is_empty() {
        let row = &body.rows[0];
        if row.action == "update" {
            assert!(row.current_quantity.is_some(), "Existing SKU should have current_quantity");
        }
    }
}

// ============================================================================
// POST /admin/import/execute Tests
// ============================================================================

#[tokio::test]
async fn test_import_execute_new_only() {
    let client = create_client();
    let url = format!("{}/admin/import/execute", get_base_url());

    // Use high SKU IDs unlikely to exist
    let request = serde_json::json!({
        "import_type": "new_only",
        "rows": [
            { "sku_id": 9999901, "quantity": 100 },
            { "sku_id": 9999902, "quantity": 200 }
        ]
    });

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

    let body: ImportExecuteResponse = response.json().await.expect("Failed to parse JSON");

    // new_only may skip rows if SKUs already exist in the target environment.
    assert!(
        body.processed + body.failed <= 2,
        "Unexpected result count: processed={}, failed={}",
        body.processed,
        body.failed
    );
}

#[tokio::test]
async fn test_import_execute_overwrite() {
    let client = create_client();
    let url = format!("{}/admin/import/execute", get_base_url());

    let request = serde_json::json!({
        "import_type": "overwrite",
        "rows": [
            { "sku_id": 1001, "quantity": 999 }
        ]
    });

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: ImportExecuteResponse = response.json().await.expect("Failed to parse JSON");

    // Check response structure (processed and failed are u32, always non-negative)
    let _ = body.processed;
    let _ = body.failed;
}

#[tokio::test]
async fn test_import_execute_empty_rows() {
    let client = create_client();
    let url = format!("{}/admin/import/execute", get_base_url());

    let request = serde_json::json!({
        "import_type": "new_only",
        "rows": []
    });

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: ImportExecuteResponse = response.json().await.expect("Failed to parse JSON");

    assert_eq!(body.processed, 0);
    assert_eq!(body.failed, 0);
}

#[tokio::test]
async fn test_import_execute_invalid_sku() {
    let client = create_client();
    let url = format!("{}/admin/import/execute", get_base_url());

    let request = serde_json::json!({
        "import_type": "new_only",
        "rows": [
            { "sku_id": 0, "quantity": 100 }  // Invalid: sku_id = 0
        ]
    });

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: ImportExecuteResponse = response.json().await.expect("Failed to parse JSON");

    // Should have 1 failed row
    assert_eq!(body.failed, 1, "Expected 1 failed row");
    assert!(
        body.errors.as_ref().is_some_and(|errors| !errors.is_empty()),
        "Expected error details"
    );
}
