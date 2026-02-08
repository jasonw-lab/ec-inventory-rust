//! Dashboard API handlers (ISSUE-007).

use axum::{extract::State, Json};
use chrono::{Duration, Utc};

use crate::api::dto::{
    AlertItem, ChartDataPoint, DashboardAlertsResponse, DashboardChartResponse,
    DashboardSummaryResponse,
};
use crate::api::error::ApiError;
use crate::api::routes::AppState;
use crate::repository::{
    IdempotencyRepository, InventoryFilter, InventoryRepository, InventorySort, LedgerRepository,
    StockStatusFilter,
};

/// Default low stock threshold
const LOW_STOCK_THRESHOLD: i32 = 10;

/// Maximum alerts to return
const MAX_ALERTS: u64 = 10;

/// GET /admin/dashboard/summary
/// Returns dashboard summary statistics.
pub async fn handle_dashboard_summary(
    State(state): State<AppState>,
) -> Result<Json<DashboardSummaryResponse>, ApiError> {
    let total_skus = state
        .inventory_repo
        .count_all()
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to count SKUs: {}", e)))?;

    let out_of_stock_count = state
        .inventory_repo
        .count_out_of_stock()
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to count out of stock: {}", e)))?;

    let low_stock_count = state
        .inventory_repo
        .count_low_stock(LOW_STOCK_THRESHOLD)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to count low stock: {}", e)))?;

    Ok(Json(DashboardSummaryResponse {
        total_skus,
        out_of_stock_count,
        low_stock_count,
        low_stock_threshold: LOW_STOCK_THRESHOLD,
    }))
}

/// GET /admin/dashboard/alerts
/// Returns active alerts (out of stock and low stock items).
pub async fn handle_dashboard_alerts(
    State(state): State<AppState>,
) -> Result<Json<DashboardAlertsResponse>, ApiError> {
    // Get out of stock items
    let out_of_stock_filter = InventoryFilter {
        sku_id: None,
        stock_status: Some(StockStatusFilter::OutOfStock),
    };
    let out_of_stock_items = state
        .inventory_repo
        .find_list(&out_of_stock_filter, InventorySort::UpdatedDesc, 0, MAX_ALERTS)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to get out of stock items: {}", e)))?;

    let out_of_stock: Vec<AlertItem> = out_of_stock_items
        .into_iter()
        .map(|item| AlertItem {
            sku_id: item.sku_id.value(),
            quantity: item.quantity.value(),
            last_updated_at: item.last_updated_at,
        })
        .collect();

    // Get low stock items
    let low_stock_filter = InventoryFilter {
        sku_id: None,
        stock_status: Some(StockStatusFilter::LowStock(LOW_STOCK_THRESHOLD)),
    };
    let low_stock_items = state
        .inventory_repo
        .find_list(&low_stock_filter, InventorySort::QuantityAsc, 0, MAX_ALERTS)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to get low stock items: {}", e)))?;

    let low_stock: Vec<AlertItem> = low_stock_items
        .into_iter()
        .map(|item| AlertItem {
            sku_id: item.sku_id.value(),
            quantity: item.quantity.value(),
            last_updated_at: item.last_updated_at,
        })
        .collect();

    // Get error count from idempotency records
    let error_count = state
        .idempotency_repo
        .count_failed()
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to count errors: {}", e)))?;

    Ok(Json(DashboardAlertsResponse {
        out_of_stock,
        low_stock,
        error_count,
    }))
}

/// GET /admin/dashboard/chart-data
/// Returns hourly inventory change statistics for the last 24 hours.
pub async fn handle_dashboard_chart(
    State(state): State<AppState>,
) -> Result<Json<DashboardChartResponse>, ApiError> {
    let now = Utc::now();
    let from = now - Duration::hours(24);

    let stats = state
        .ledger_repo
        .get_hourly_stats(from, now)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to get chart data: {}", e)))?;

    let data: Vec<ChartDataPoint> = stats
        .into_iter()
        .map(|s| ChartDataPoint {
            hour: s.hour,
            decrease_count: s.decrease_count,
            compensate_count: s.compensate_count,
        })
        .collect();

    Ok(Json(DashboardChartResponse { data }))
}
