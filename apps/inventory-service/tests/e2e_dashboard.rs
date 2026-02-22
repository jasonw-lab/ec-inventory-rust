//! E2E tests for Dashboard API (/admin/dashboard/*).
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (default: "http://127.0.0.1:8080")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://127.0.0.1:8080 cargo test --test e2e_dashboard -- --test-threads=1
//! ```

use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

// ============================================================================
// Response DTOs
// ============================================================================

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct DashboardSummaryResponse {
    total_skus: u64,
    out_of_stock_count: u64,
    low_stock_count: u64,
    low_stock_threshold: i32,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct DashboardAlertsResponse {
    out_of_stock: Vec<AlertItem>,
    low_stock: Vec<AlertItem>,
    error_count: u64,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct AlertItem {
    sku_id: u64,
    quantity: i32,
    last_updated_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct DashboardChartResponse {
    data: Vec<ChartDataPoint>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ChartDataPoint {
    hour: String,
    decrease_count: u64,
    compensate_count: u64,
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
// GET /admin/dashboard/summary Tests
// ============================================================================

#[tokio::test]
async fn test_dashboard_summary_success() {
    let client = create_client();
    let url = format!("{}/admin/dashboard/summary", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: DashboardSummaryResponse = response.json().await.expect("Failed to parse JSON");

    // Verify reasonable values
    assert!(body.low_stock_threshold >= 0, "Threshold should be non-negative");
    assert!(
        body.out_of_stock_count <= body.total_skus,
        "Out of stock count should be <= total SKUs"
    );
    assert!(
        body.low_stock_count <= body.total_skus,
        "Low stock count should be <= total SKUs"
    );
}

#[tokio::test]
async fn test_dashboard_summary_structure() {
    let client = create_client();
    let url = format!("{}/admin/dashboard/summary", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify all required fields exist
    assert!(body.get("total_skus").is_some(), "Missing total_skus");
    assert!(body.get("out_of_stock_count").is_some(), "Missing out_of_stock_count");
    assert!(body.get("low_stock_count").is_some(), "Missing low_stock_count");
    assert!(body.get("low_stock_threshold").is_some(), "Missing low_stock_threshold");
}

// ============================================================================
// GET /admin/dashboard/alerts Tests
// ============================================================================

#[tokio::test]
async fn test_dashboard_alerts_success() {
    let client = create_client();
    let url = format!("{}/admin/dashboard/alerts", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: DashboardAlertsResponse = response.json().await.expect("Failed to parse JSON");

    // All out_of_stock items should have quantity = 0
    for item in &body.out_of_stock {
        assert_eq!(item.quantity, 0, "Out of stock item should have quantity 0");
    }

    // All low_stock items should have quantity > 0
    for item in &body.low_stock {
        assert!(item.quantity > 0, "Low stock item should have quantity > 0");
    }
}

#[tokio::test]
async fn test_dashboard_alerts_structure() {
    let client = create_client();
    let url = format!("{}/admin/dashboard/alerts", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify all required fields exist
    assert!(body.get("out_of_stock").is_some(), "Missing out_of_stock");
    assert!(body.get("low_stock").is_some(), "Missing low_stock");
    assert!(body.get("error_count").is_some(), "Missing error_count");
}

// ============================================================================
// GET /admin/dashboard/chart-data Tests
// ============================================================================

#[tokio::test]
async fn test_dashboard_chart_data_success() {
    let client = create_client();
    let url = format!("{}/admin/dashboard/chart-data", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(
        response.status().as_u16(),
        200,
        "Expected 200, got {}",
        response.status()
    );

    let body: DashboardChartResponse = response.json().await.expect("Failed to parse JSON");

    // Chart data should have at most 24 data points (last 24 hours)
    assert!(body.data.len() <= 24, "Expected at most 24 data points");

    // Verify each data point exists (counts are u32, always non-negative)
    for point in &body.data {
        assert!(point.hour.len() > 0, "Hour should not be empty");
    }
}

#[tokio::test]
async fn test_dashboard_chart_data_structure() {
    let client = create_client();
    let url = format!("{}/admin/dashboard/chart-data", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");

    // Verify data array exists
    assert!(body.get("data").is_some(), "Missing data");
    assert!(body.get("data").unwrap().is_array(), "data should be an array");
}
