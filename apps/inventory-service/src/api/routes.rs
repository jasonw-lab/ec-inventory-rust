use axum::{
    routing::get,
    Router,
};
use std::sync::Arc;
use sea_orm::DatabaseConnection;

pub fn create_router(db: Arc<DatabaseConnection>) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .with_state(db)
}

async fn health_check() -> &'static str {
    "OK"
}

async fn readiness_check(
    axum::extract::State(db): axum::extract::State<Arc<DatabaseConnection>>,
) -> Result<&'static str, String> {
    use crate::infrastructure::persistence::database::check_connection;

    check_connection(&db)
        .await
        .map(|_| "OK")
        .map_err(|e| format!("Database connection failed: {}", e))
}
