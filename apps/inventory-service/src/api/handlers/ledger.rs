//! Ledger API handlers (ISSUE-009).

use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};

use crate::api::dto::{LedgerEntry, LedgerListQuery, LedgerListResponse, PaginationInfo};
use crate::api::error::ApiError;
use crate::api::routes::AppState;
use crate::domain::OperationType;
use crate::repository::{LedgerFilter, LedgerRepository};

/// Maximum items per page
const MAX_PER_PAGE: u32 = 100;

/// Maximum CSV export rows
const MAX_EXPORT_ROWS: u64 = 10000;

/// GET /admin/ledger
/// Lists ledger entries with filtering and pagination.
pub async fn handle_list_ledger(
    State(state): State<AppState>,
    Query(query): Query<LedgerListQuery>,
) -> Result<Json<LedgerListResponse>, ApiError> {
    // Validate and sanitize pagination
    let page = query.page.max(1);
    let per_page = query.per_page.clamp(1, MAX_PER_PAGE);
    let offset = ((page - 1) * per_page) as u64;
    let limit = per_page as u64;

    // Build filter
    let filter = build_ledger_filter(&query)?;

    // Get total count
    let total_items = state
        .ledger_repo
        .count(&filter)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to count ledger: {}", e)))?;

    // Get entries
    let entries = state
        .ledger_repo
        .find_list(&filter, offset, limit)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to list ledger: {}", e)))?;

    // Convert to response
    let entries: Vec<LedgerEntry> = entries
        .into_iter()
        .map(|entry| LedgerEntry {
            id: entry.id.unwrap_or(0),
            operation_id: entry.operation_id.value().to_string(),
            target_operation_id: entry.target_operation_id.map(|id| id.value().to_string()),
            sku_id: entry.sku_id.value(),
            operation_type: entry.operation_type.as_str().to_string(),
            change_amount: entry.change_amount,
            before_quantity: entry.before_quantity,
            after_quantity: entry.after_quantity,
            reason: entry.reason,
            created_at: entry.created_at,
        })
        .collect();

    let total_pages = ((total_items as f64) / (per_page as f64)).ceil() as u32;

    Ok(Json(LedgerListResponse {
        entries,
        pagination: PaginationInfo {
            page,
            per_page,
            total_items,
            total_pages,
        },
    }))
}

/// GET /admin/ledger/export
/// Exports ledger entries as CSV.
pub async fn handle_export_ledger(
    State(state): State<AppState>,
    Query(query): Query<LedgerListQuery>,
) -> Result<impl IntoResponse, ApiError> {
    // Build filter
    let filter = build_ledger_filter(&query)?;

    // Get entries (limit to MAX_EXPORT_ROWS)
    let entries = state
        .ledger_repo
        .find_list(&filter, 0, MAX_EXPORT_ROWS)
        .await
        .map_err(|e| ApiError::InternalError(format!("failed to export ledger: {}", e)))?;

    // Build CSV content
    let mut csv = String::new();
    csv.push_str("id,operation_id,target_operation_id,sku_id,operation_type,change_amount,before_quantity,after_quantity,reason,created_at\n");

    for entry in entries {
        let target_op_id = entry
            .target_operation_id
            .map(|id| id.value().to_string())
            .unwrap_or_default();
        let reason = entry.reason.unwrap_or_default().replace(',', ";");

        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            entry.id.unwrap_or(0),
            entry.operation_id.value(),
            target_op_id,
            entry.sku_id.value(),
            entry.operation_type.as_str(),
            entry.change_amount,
            entry.before_quantity,
            entry.after_quantity,
            reason,
            entry.created_at.format("%Y-%m-%d %H:%M:%S"),
        ));
    }

    // Create response with CSV headers
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        "text/csv; charset=utf-8".parse().unwrap(),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        "attachment; filename=\"ledger.csv\"".parse().unwrap(),
    );

    Ok((StatusCode::OK, headers, csv))
}

/// Builds a LedgerFilter from query parameters.
fn build_ledger_filter(query: &LedgerListQuery) -> Result<LedgerFilter, ApiError> {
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

    Ok(LedgerFilter {
        sku_id: query.sku_id,
        operation_types,
        start_date: query.start_date,
        end_date: query.end_date,
        operation_id_prefix: query.operation_id.clone(),
    })
}
