//! Admin API handlers for inventory management.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::api::dto::{
    AdjustmentRequest, AdjustmentResponse, AdjustmentType, HistoryListResponse, HistoryQuery,
    HistoryEntry, InventoryDetailResponse, InventoryListItem, InventoryListQuery,
    InventoryListResponse, InventorySortOrder, PaginationInfo, StockStatus,
};
use crate::api::error::ApiError;
use crate::api::routes::AppState;
use crate::domain::{OperationId, SkuId};
use crate::repository::{InventoryFilter, InventoryRepository, InventorySort, LedgerRepository, StockStatusFilter};

/// Default low stock threshold
const LOW_STOCK_THRESHOLD: i32 = 10;

/// Maximum items per page
const MAX_PER_PAGE: u32 = 100;

/// GET /admin/inventory
/// Lists inventory items with filtering, sorting, and pagination.
pub async fn handle_list_inventory(
    State(state): State<AppState>,
    Query(query): Query<InventoryListQuery>,
) -> Result<Json<InventoryListResponse>, ApiError> {
    // Validate and sanitize pagination
    let page = query.page.max(1);
    let per_page = query.per_page.clamp(1, MAX_PER_PAGE);
    let offset = ((page - 1) * per_page) as u64;
    let limit = per_page as u64;

    // Build filter
    let filter = InventoryFilter {
        sku_id: query.sku_id,
        stock_status: match query.status.unwrap_or_default() {
            StockStatus::All => None,
            StockStatus::OutOfStock => Some(StockStatusFilter::OutOfStock),
            StockStatus::LowStock => Some(StockStatusFilter::LowStock(LOW_STOCK_THRESHOLD)),
            StockStatus::Normal => Some(StockStatusFilter::Normal(LOW_STOCK_THRESHOLD)),
        },
    };

    // Build sort
    let sort = match query.sort.unwrap_or_default() {
        InventorySortOrder::SkuAsc => InventorySort::SkuAsc,
        InventorySortOrder::QuantityAsc => InventorySort::QuantityAsc,
        InventorySortOrder::UpdatedDesc => InventorySort::UpdatedDesc,
    };

    // Get total count
    let total_items = state.inventory_repo.count(&filter).await.map_err(|e| {
        ApiError::InternalError(format!("failed to count inventory: {}", e))
    })?;

    // Get items
    let items = state
        .inventory_repo
        .find_list(&filter, sort, offset, limit)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to list inventory: {}", e)))?;

    // Convert to response
    let items: Vec<InventoryListItem> = items
        .into_iter()
        .map(|item| {
            let status = determine_stock_status(item.quantity.value());
            InventoryListItem {
                sku_id: item.sku_id.value(),
                quantity: item.quantity.value(),
                status,
                created_at: item.created_at,
                last_updated_at: item.last_updated_at,
            }
        })
        .collect();

    let total_pages = ((total_items as f64) / (per_page as f64)).ceil() as u32;

    Ok(Json(InventoryListResponse {
        items,
        pagination: PaginationInfo {
            page,
            per_page,
            total_items,
            total_pages,
        },
    }))
}

/// GET /admin/inventory/{sku_id}
/// Gets inventory detail for a specific SKU.
pub async fn handle_get_inventory_detail(
    State(state): State<AppState>,
    Path(sku_id): Path<u64>,
) -> Result<Json<InventoryDetailResponse>, ApiError> {
    let sku_id = SkuId::new(sku_id).map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let result = state
        .inventory_service
        .get_inventory_detail(sku_id)
        .await?;

    let status = determine_stock_status(result.quantity);

    Ok(Json(InventoryDetailResponse {
        sku_id: result.sku_id,
        quantity: result.quantity,
        status,
        created_at: result.created_at,
        last_updated_at: result.last_updated_at,
    }))
}

/// POST /admin/inventory/{sku_id}/adjustments
/// Creates an inventory adjustment.
pub async fn handle_create_adjustment(
    State(state): State<AppState>,
    Path(sku_id): Path<u64>,
    Json(request): Json<AdjustmentRequest>,
) -> Result<(StatusCode, Json<AdjustmentResponse>), ApiError> {
    // Validate request
    request
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let sku_id = SkuId::new(sku_id).map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Generate operation ID
    let operation_id_str = format!("adj-{}", Uuid::new_v4());
    let operation_id = OperationId::new(&operation_id_str)
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Calculate change (positive for increase, negative for decrease)
    let change = match request.adjustment_type {
        AdjustmentType::Increase => request.quantity,
        AdjustmentType::Decrease => -request.quantity,
    };

    let result = state
        .inventory_service
        .adjust(
            operation_id,
            sku_id,
            change,
            request.reason.clone(),
            request.last_updated_at,
        )
        .await?;

    let adjustment_type_str = match request.adjustment_type {
        AdjustmentType::Increase => "increase",
        AdjustmentType::Decrease => "decrease",
    };

    let status = if result.is_replay {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };

    Ok((
        status,
        Json(AdjustmentResponse {
            operation_id: result.operation_id,
            sku_id: result.sku_id,
            adjustment_type: adjustment_type_str.to_string(),
            quantity: request.quantity,
            before_quantity: result.before_quantity,
            after_quantity: result.after_quantity,
            reason: request.reason,
            adjusted_at: result.adjusted_at,
        }),
    ))
}

/// GET /admin/inventory/{sku_id}/history
/// Gets inventory change history for a specific SKU.
pub async fn handle_get_history(
    State(state): State<AppState>,
    Path(sku_id): Path<u64>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<HistoryListResponse>, ApiError> {
    let sku_id_domain =
        SkuId::new(sku_id).map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Validate and sanitize pagination
    let page = query.page.max(1);
    let per_page = query.per_page.clamp(1, MAX_PER_PAGE);
    let offset = ((page - 1) * per_page) as u64;
    let limit = per_page as u64;

    // Get total count
    let total_items = state
        .ledger_repo
        .count_by_sku(sku_id_domain)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to count history: {}", e)))?;

    // Get history entries
    let entries = state
        .ledger_repo
        .find_by_sku(sku_id_domain, limit, offset)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to get history: {}", e)))?;

    // Convert to response
    let entries: Vec<HistoryEntry> = entries
        .into_iter()
        .map(|entry| HistoryEntry {
            id: entry.id.unwrap_or(0),
            operation_id: entry.operation_id.value().to_string(),
            target_operation_id: entry.target_operation_id.map(|id| id.value().to_string()),
            operation_type: entry.operation_type.as_str().to_string(),
            change_amount: entry.change_amount,
            before_quantity: entry.before_quantity,
            after_quantity: entry.after_quantity,
            reason: entry.reason,
            created_at: entry.created_at,
        })
        .collect();

    let total_pages = ((total_items as f64) / (per_page as f64)).ceil() as u32;

    Ok(Json(HistoryListResponse {
        entries,
        pagination: PaginationInfo {
            page,
            per_page,
            total_items,
            total_pages,
        },
    }))
}

/// Determines stock status based on quantity.
fn determine_stock_status(quantity: i32) -> String {
    if quantity == 0 {
        "out_of_stock".to_string()
    } else if quantity < LOW_STOCK_THRESHOLD {
        "low_stock".to_string()
    } else {
        "normal".to_string()
    }
}
