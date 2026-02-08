//! Axum router configuration.

use axum::{
    routing::{get, post},
    Router,
};
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tower_http::timeout::TimeoutLayer;
use std::time::Duration;

use crate::repository::{
    IdempotencyRepositoryImpl, InventoryRepositoryImpl, LedgerRepositoryImpl,
};
use crate::service::InventoryService;

use super::handlers::{
    handle_compensate, handle_create_adjustment, handle_decrease, handle_get_history,
    handle_get_inventory, handle_get_inventory_detail, handle_list_inventory,
};

/// Application state shared across handlers.
#[derive(Clone)]
pub struct AppState {
    pub inventory_service: Arc<
        InventoryService<InventoryRepositoryImpl, IdempotencyRepositoryImpl, LedgerRepositoryImpl>,
    >,
    pub inventory_repo: Arc<InventoryRepositoryImpl>,
    pub ledger_repo: Arc<LedgerRepositoryImpl>,
}

/// Creates the application router with all routes.
pub fn create_router(db: Arc<DatabaseConnection>) -> Router {
    // Create repositories
    let inventory_repo = Arc::new(InventoryRepositoryImpl::new((*db).clone()));
    let idempotency_repo = Arc::new(IdempotencyRepositoryImpl::new((*db).clone()));
    let ledger_repo = Arc::new(LedgerRepositoryImpl::new((*db).clone()));

    // Create service
    let inventory_service = Arc::new(InventoryService::new(
        (*db).clone(),
        inventory_repo.clone(),
        idempotency_repo,
        ledger_repo.clone(),
    ));

    let state = AppState {
        inventory_service,
        inventory_repo,
        ledger_repo,
    };

    // Build public API routes (v1)
    let v1_routes = Router::new()
        .route("/inventory/decrease", post(handle_decrease))
        .route("/inventory/compensate", post(handle_compensate))
        .route("/inventory/{sku_id}", get(handle_get_inventory));

    // Build admin API routes
    let admin_routes = Router::new()
        .route("/inventory", get(handle_list_inventory))
        .route("/inventory/{sku_id}", get(handle_get_inventory_detail))
        .route("/inventory/{sku_id}/adjustments", post(handle_create_adjustment))
        .route("/inventory/{sku_id}/history", get(handle_get_history));

    Router::new()
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .nest("/v1", v1_routes)
        .nest("/admin", admin_routes)
        .layer(TimeoutLayer::new(Duration::from_secs(30)))
        .with_state(state)
}

async fn health_check() -> &'static str {
    "OK"
}

async fn readiness_check() -> &'static str {
    // TODO: Add actual readiness checks (DB connection, etc.)
    "OK"
}
