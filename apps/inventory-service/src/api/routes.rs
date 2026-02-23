//! Axum router configuration.

use axum::{
    routing::{get, post, put},
    Router,
};
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::timeout::TimeoutLayer;
use std::time::Duration;

use crate::auth::{LocalRs256Provider, RateLimiter};
use crate::repository::{
    IdempotencyRepositoryImpl, InventoryRepositoryImpl, LedgerRepositoryImpl,
    RefreshTokenRepositoryImpl, UserRepositoryImpl,
};
use crate::service::{AuthService, InventoryService};

use super::handlers::{
    handle_change_password, handle_compensate, handle_create_adjustment, handle_dashboard_alerts,
    handle_dashboard_chart, handle_dashboard_summary, handle_decrease, handle_export_ledger,
    handle_get_history, handle_get_idempotency, handle_get_inventory, handle_get_inventory_detail,
    handle_get_me, handle_get_settings, handle_import_execute, handle_import_preview,
    handle_list_idempotency, handle_list_inventory, handle_list_ledger, handle_list_users,
    handle_create_user, handle_login, handle_logout, handle_refresh, handle_update_settings,
    handle_reset_user_password, handle_update_user,
};

/// Runtime settings that can be updated.
#[derive(Debug, Clone)]
pub struct RuntimeSettings {
    pub low_stock_threshold: i32,
    pub idempotency_ttl_days: i32,
}

impl Default for RuntimeSettings {
    fn default() -> Self {
        Self {
            low_stock_threshold: 10,
            idempotency_ttl_days: 7,
        }
    }
}

/// Type alias for the auth service with concrete repository types.
pub type ConcreteAuthService = AuthService<
    UserRepositoryImpl,
    RefreshTokenRepositoryImpl,
    LocalRs256Provider,
>;

/// Application state shared across handlers.
#[derive(Clone)]
pub struct AppState {
    pub inventory_service: Arc<
        InventoryService<InventoryRepositoryImpl, IdempotencyRepositoryImpl, LedgerRepositoryImpl>,
    >,
    pub inventory_repo: Arc<InventoryRepositoryImpl>,
    pub ledger_repo: Arc<LedgerRepositoryImpl>,
    pub idempotency_repo: Arc<IdempotencyRepositoryImpl>,
    pub settings: Arc<RwLock<RuntimeSettings>>,
    // Authentication
    pub auth_service: Arc<ConcreteAuthService>,
    pub auth_provider: Arc<LocalRs256Provider>,
}

/// Dependencies for creating the router.
pub struct RouterDeps {
    pub db: Arc<DatabaseConnection>,
    pub auth_provider: Arc<LocalRs256Provider>,
    pub rate_limiter: Arc<RateLimiter>,
}

/// Creates the application router with all routes.
pub fn create_router(deps: RouterDeps) -> Router {
    let db = deps.db;

    // Create repositories
    let inventory_repo = Arc::new(InventoryRepositoryImpl::new((*db).clone()));
    let idempotency_repo = Arc::new(IdempotencyRepositoryImpl::new((*db).clone()));
    let ledger_repo = Arc::new(LedgerRepositoryImpl::new((*db).clone()));
    let user_repo = Arc::new(UserRepositoryImpl::new((*db).clone()));
    let refresh_token_repo = Arc::new(RefreshTokenRepositoryImpl::new((*db).clone()));

    // Create services
    let inventory_service = Arc::new(InventoryService::new(
        (*db).clone(),
        inventory_repo.clone(),
        idempotency_repo.clone(),
        ledger_repo.clone(),
    ));

    let auth_service = Arc::new(AuthService::new(
        user_repo,
        refresh_token_repo,
        deps.auth_provider.clone(),
        deps.rate_limiter,
    ));

    let state = AppState {
        inventory_service,
        inventory_repo,
        ledger_repo,
        idempotency_repo,
        settings: Arc::new(RwLock::new(RuntimeSettings::default())),
        auth_service,
        auth_provider: deps.auth_provider,
    };

    // Build auth routes (no authentication required)
    let auth_routes = Router::new()
        .route("/login", post(handle_login))
        .route("/refresh", post(handle_refresh))
        .route("/logout", post(handle_logout));

    // Build public API routes (v1)
    let v1_routes = Router::new()
        .route("/inventory/decrease", post(handle_decrease))
        .route("/inventory/compensate", post(handle_compensate))
        .route("/inventory/:sku_id", get(handle_get_inventory));

    // Build admin API routes (authentication required)
    let admin_routes = Router::new()
        // User management (ISSUE-042)
        .route("/users", get(handle_list_users).post(handle_create_user))
        .route("/users/:id", put(handle_update_user))
        .route("/users/:id/password", put(handle_reset_user_password))
        .route("/users/me", get(handle_get_me))
        .route("/users/me/password", put(handle_change_password))
        // ISSUE-008: Inventory management
        .route("/inventory", get(handle_list_inventory))
        .route("/inventory/:sku_id", get(handle_get_inventory_detail))
        .route("/inventory/:sku_id/adjustments", post(handle_create_adjustment))
        .route("/inventory/:sku_id/history", get(handle_get_history))
        // ISSUE-007: Dashboard
        .route("/dashboard/summary", get(handle_dashboard_summary))
        .route("/dashboard/alerts", get(handle_dashboard_alerts))
        .route("/dashboard/chart-data", get(handle_dashboard_chart))
        // ISSUE-009: Ledger
        .route("/ledger", get(handle_list_ledger))
        .route("/ledger/export", get(handle_export_ledger))
        // ISSUE-010: Idempotency records
        .route("/idempotency-records", get(handle_list_idempotency))
        .route("/idempotency-records/:operation_id", get(handle_get_idempotency))
        // ISSUE-011: Import
        .route("/import/preview", post(handle_import_preview))
        .route("/import/execute", post(handle_import_execute))
        // ISSUE-012: Settings
        .route("/settings", get(handle_get_settings))
        .route("/settings", put(handle_update_settings));

    Router::new()
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .nest("/auth", auth_routes)
        .nest("/v1", v1_routes)
        // Keep backward compatibility for admin API base path.
        // Some environments route admin APIs under /v1/admin.
        .nest("/admin", admin_routes.clone())
        .nest("/v1/admin", admin_routes)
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
