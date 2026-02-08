//! Import API handlers (ISSUE-011).

use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::api::dto::{
    ImportError, ImportExecuteRequest, ImportExecuteResponse, ImportPreviewResponse,
    ImportPreviewRow, ImportRow, ImportStats, ImportType,
};
use crate::api::error::ApiError;
use crate::api::routes::AppState;
use crate::domain::{OperationId, SkuId};
use crate::repository::InventoryRepository;

/// Maximum rows allowed in import
const MAX_IMPORT_ROWS: usize = 10000;

/// POST /admin/import/preview
/// Previews CSV import data.
pub async fn handle_import_preview(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<ImportPreviewResponse>, ApiError> {
    // Extract CSV data from multipart
    let mut csv_data = String::new();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::ValidationError(format!("failed to read multipart: {}", e)))?
    {
        if field.name() == Some("file") {
            csv_data = field
                .text()
                .await
                .map_err(|e| ApiError::ValidationError(format!("failed to read file: {}", e)))?;
            break;
        }
    }

    if csv_data.is_empty() {
        return Err(ApiError::ValidationError("no file uploaded".to_string()));
    }

    // Parse CSV and build preview
    let mut rows = Vec::new();
    let mut stats = ImportStats {
        total: 0,
        valid: 0,
        errors: 0,
        skipped: 0,
    };

    for (index, line) in csv_data.lines().enumerate() {
        // Skip header row
        if index == 0 && (line.starts_with("sku_id") || line.starts_with("SKU")) {
            continue;
        }

        if line.trim().is_empty() {
            continue;
        }

        stats.total += 1;

        if stats.total as usize > MAX_IMPORT_ROWS {
            return Err(ApiError::ValidationError(format!(
                "maximum {} rows allowed",
                MAX_IMPORT_ROWS
            )));
        }

        let row_number = stats.total;
        let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();

        if parts.len() < 2 {
            rows.push(ImportPreviewRow {
                row_number,
                sku_id: 0,
                quantity: 0,
                current_quantity: None,
                action: "error".to_string(),
                error: Some("invalid row format: expected sku_id,quantity".to_string()),
            });
            stats.errors += 1;
            continue;
        }

        // Parse SKU ID
        let sku_id = match parts[0].parse::<u64>() {
            Ok(id) if id > 0 => id,
            _ => {
                rows.push(ImportPreviewRow {
                    row_number,
                    sku_id: 0,
                    quantity: 0,
                    current_quantity: None,
                    action: "error".to_string(),
                    error: Some("invalid sku_id".to_string()),
                });
                stats.errors += 1;
                continue;
            }
        };

        // Parse quantity
        let quantity = match parts[1].parse::<i32>() {
            Ok(q) if q >= 0 => q,
            _ => {
                rows.push(ImportPreviewRow {
                    row_number,
                    sku_id,
                    quantity: 0,
                    current_quantity: None,
                    action: "error".to_string(),
                    error: Some("invalid quantity (must be non-negative integer)".to_string()),
                });
                stats.errors += 1;
                continue;
            }
        };

        // Check if SKU exists
        let sku_id_domain = match SkuId::new(sku_id) {
            Ok(id) => id,
            Err(_) => {
                rows.push(ImportPreviewRow {
                    row_number,
                    sku_id,
                    quantity,
                    current_quantity: None,
                    action: "error".to_string(),
                    error: Some("invalid sku_id".to_string()),
                });
                stats.errors += 1;
                continue;
            }
        };

        let current = state
            .inventory_repo
            .find_by_id(sku_id_domain)
            .await
            .map_err(|e| ApiError::InternalError(format!("failed to check SKU: {}", e)))?;

        let (action, current_quantity) = match current {
            Some(item) => ("update".to_string(), Some(item.quantity.value())),
            None => ("new".to_string(), None),
        };

        rows.push(ImportPreviewRow {
            row_number,
            sku_id,
            quantity,
            current_quantity,
            action,
            error: None,
        });
        stats.valid += 1;
    }

    Ok(Json(ImportPreviewResponse { rows, stats }))
}

/// POST /admin/import/execute
/// Executes the import operation.
pub async fn handle_import_execute(
    State(state): State<AppState>,
    Json(request): Json<ImportExecuteRequest>,
) -> Result<(StatusCode, Json<ImportExecuteResponse>), ApiError> {
    if request.rows.len() > MAX_IMPORT_ROWS {
        return Err(ApiError::ValidationError(format!(
            "maximum {} rows allowed",
            MAX_IMPORT_ROWS
        )));
    }

    let mut processed = 0u32;
    let mut failed = 0u32;
    let mut errors = Vec::new();

    for (index, row) in request.rows.iter().enumerate() {
        let row_number = (index + 1) as u32;

        // Validate SKU ID
        let sku_id = match SkuId::new(row.sku_id) {
            Ok(id) => id,
            Err(e) => {
                errors.push(ImportError {
                    row_number,
                    sku_id: row.sku_id,
                    message: format!("invalid sku_id: {}", e),
                });
                failed += 1;
                continue;
            }
        };

        // Check current state
        let current = state
            .inventory_repo
            .find_by_id(sku_id)
            .await
            .map_err(|e| ApiError::InternalError(format!("failed to check SKU: {}", e)))?;

        let (quantity_change, should_process) = match (&request.import_type, &current) {
            (ImportType::NewOnly, Some(_)) => {
                // Skip existing
                (0, false)
            }
            (ImportType::NewOnly, None) => {
                // New item, set quantity
                (row.quantity, true)
            }
            (ImportType::Overwrite, _) => {
                // Overwrite: calculate change from current
                let current_qty = current.as_ref().map(|c| c.quantity.value()).unwrap_or(0);
                (row.quantity - current_qty, true)
            }
            (ImportType::Adjust, Some(item)) => {
                // Adjust: apply the quantity as a delta
                let new_qty = item.quantity.value() + row.quantity;
                if new_qty < 0 {
                    errors.push(ImportError {
                        row_number,
                        sku_id: row.sku_id,
                        message: "adjustment would result in negative quantity".to_string(),
                    });
                    failed += 1;
                    continue;
                }
                (row.quantity, true)
            }
            (ImportType::Adjust, None) => {
                // Cannot adjust non-existent item
                errors.push(ImportError {
                    row_number,
                    sku_id: row.sku_id,
                    message: "cannot adjust non-existent SKU".to_string(),
                });
                failed += 1;
                continue;
            }
        };

        if !should_process {
            continue;
        }

        // Generate operation ID
        let operation_id_str = format!("import-{}", Uuid::new_v4());
        let operation_id = match OperationId::new(&operation_id_str) {
            Ok(id) => id,
            Err(e) => {
                errors.push(ImportError {
                    row_number,
                    sku_id: row.sku_id,
                    message: format!("internal error: {}", e),
                });
                failed += 1;
                continue;
            }
        };

        // Execute import (using adjust for both new and existing)
        let reason = format!("CSV import ({:?})", request.import_type);
        let result = if current.is_some() {
            state
                .inventory_service
                .adjust(
                    operation_id,
                    sku_id,
                    quantity_change,
                    reason,
                    current.as_ref().unwrap().last_updated_at,
                )
                .await
        } else {
            // Create new item
            state
                .inventory_service
                .create_inventory(operation_id, sku_id, row.quantity, reason)
                .await
        };

        match result {
            Ok(_) => processed += 1,
            Err(e) => {
                errors.push(ImportError {
                    row_number,
                    sku_id: row.sku_id,
                    message: e.to_string(),
                });
                failed += 1;
            }
        }
    }

    Ok((
        StatusCode::OK,
        Json(ImportExecuteResponse {
            processed,
            failed,
            errors,
        }),
    ))
}
