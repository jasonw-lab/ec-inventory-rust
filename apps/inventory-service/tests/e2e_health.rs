//! E2E tests for health check endpoints.
//!
//! # Environment Variables
//! - `E2E_BASE_URL`: Base URL of the API (default: "http://127.0.0.1:3000")
//!
//! # Running Tests
//! ```sh
//! E2E_BASE_URL=http://127.0.0.1:3000 cargo test --test e2e_health
//! ```

use reqwest::Client;
use std::time::Duration;

fn get_base_url() -> String {
    std::env::var("E2E_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:3000".to_string())
}

fn create_client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("Failed to create HTTP client")
}

#[tokio::test]
async fn test_health_check() {
    let client = create_client();
    let url = format!("{}/health", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200, "Health check failed");

    let body = response.text().await.expect("Failed to read response body");
    assert_eq!(body, "OK");
}

#[tokio::test]
async fn test_readiness_check() {
    let client = create_client();
    let url = format!("{}/ready", get_base_url());

    let response = client.get(&url).send().await.expect("Failed to send request");

    assert_eq!(response.status().as_u16(), 200, "Readiness check failed");

    let body = response.text().await.expect("Failed to read response body");
    assert_eq!(body, "OK");
}
