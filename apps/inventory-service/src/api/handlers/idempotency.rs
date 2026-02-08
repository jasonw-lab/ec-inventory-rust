//! Idempotency Records API handlers (ISSUE-010).

use axum::{
    extract::{Path, Query, State},
    Json,
};

use crate::api::dto::{
    IdempotencyListQuery, IdempotencyListResponse, IdempotencyRecordDto, PaginationInfo,
};
use crate::api::error::ApiError;
use crate::api::routes::AppState;
use crate::domain::{OperationId, OperationStatus, OperationType};
use crate::repository::{IdempotencyFilter, IdempotencyRepository};

/// Maximum items per page
const MAX_PER_PAGE: u32 = 100;

/// GET /admin/idempotency-records
/// Lists idempotency records with filtering and pagination.
pub async fn handle_list_idempotency(
    State(state): State<AppState>,
    Query(query): Query<IdempotencyListQuery>,
) -> Result<Json<IdempotencyListResponse>, ApiError> {
    // Validate and sanitize pagination
    let page = query.page.max(1);
    let per_page = query.per_page.clamp(1, MAX_PER_PAGE);
    let offset = ((page - 1) * per_page) as u64;
    let limit = per_page as u64;

    // Build filter
    let filter = build_idempotency_filter(&query)?;

    // Get total count
    let total_items = state
        .idempotency_repo
        .count(&filter)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to count records: {}", e)))?;

    // Get records
    let records = state
        .idempotency_repo
        .find_list(&filter, offset, limit)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to list records: {}", e)))?;

    // Convert to response
    let records: Vec<IdempotencyRecordDto> = records
        .into_iter()
        .map(|record| IdempotencyRecordDto {
            operation_id: record.operation_id.value().to_string(),
            sku_id: record.sku_id.value(),
            operation_type: record.operation_type.as_str().to_string(),
            quantity: record.quantity,
            target_operation_id: record.target_operation_id.map(|id| id.value().to_string()),
            status: record.status.as_str().to_string(),
            error_code: record.error_code,
            error_message: record.error_message,
            seen_count: record.seen_count,
            created_at: record.created_at,
            last_seen_at: record.last_seen_at,
        })
        .collect();

    let total_pages = ((total_items as f64) / (per_page as f64)).ceil() as u32;

    Ok(Json(IdempotencyListResponse {
        records,
        pagination: PaginationInfo {
            page,
            per_page,
            total_items,
            total_pages,
        },
    }))
}

/// GET /admin/idempotency-records/{operation_id}
/// Gets a specific idempotency record.
pub async fn handle_get_idempotency(
    State(state): State<AppState>,
    Path(operation_id): Path<String>,
) -> Result<Json<IdempotencyRecordDto>, ApiError> {
    let operation_id =
        OperationId::new(&operation_id).map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let record = state
        .idempotency_repo
        .find_by_id_readonly(&operation_id)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to get record: {}", e)))?
        .ok_or_else(|| ApiError::NotFound(format!("operation_id {} not found", operation_id.value())))?;

    let target_op_id = record
        .target_operation_id
        .map(|id: crate::domain::OperationId| id.value().to_string());

    Ok(Json(IdempotencyRecordDto {
        operation_id: record.operation_id.value().to_string(),
        sku_id: record.sku_id.value(),
        operation_type: record.operation_type.as_str().to_string(),
        quantity: record.quantity,
        target_operation_id: target_op_id,
        status: record.status.as_str().to_string(),
        error_code: record.error_code,
        error_message: record.error_message,
        seen_count: record.seen_count,
        created_at: record.created_at,
        last_seen_at: record.last_seen_at,
    }))
}

/// Builds an IdempotencyFilter from query parameters.
fn build_idempotency_filter(query: &IdempotencyListQuery) -> Result<IdempotencyFilter, ApiError> {
    // Parse statuses
    let statuses = if let Some(ref status_str) = query.status {
        let statuses: Result<Vec<OperationStatus>, _> = status_str
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| match s.trim().to_uppercase().as_str() {
                "APPLIED" => Ok(OperationStatus::Applied),
                "SKIPPED" => Ok(OperationStatus::Skipped),
                "FAILED" => Ok(OperationStatus::Failed),
                other => Err(format!("invalid status: {}", other)),
            })
            .collect();
        Some(statuses.map_err(|e| ApiError::ValidationError(e))?)
    } else {
        None
    };

    // Parse operation types
    let operation_types = if let Some(ref types_str) = query.operation_type {
        let types: Result<Vec<OperationType>, _> = types_str
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| OperationType::try_from(s.trim()))
            .collect();
        Some(types.map_err(|e| ApiError::ValidationError(format!("invalid operation type: {}", e)))?)
    } else {
        None
    };

    Ok(IdempotencyFilter {
        operation_id: query.operation_id.clone(),
        operation_id_prefix: query.prefix,
        statuses,
        operation_types,
    })
}
