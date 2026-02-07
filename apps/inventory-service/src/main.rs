use inventory_service::{
    api::create_router,
    config::Settings,
    infrastructure::{create_connection_pool, init_tracing},
};
use std::sync::Arc;
use tokio::signal;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if present (ignoring errors if not found)
    let _ = dotenvy::dotenv();

    let settings = Settings::new()?;
    settings.validate().map_err(|e| anyhow::anyhow!(e))?;

    init_tracing(&settings.logging.level, &settings.logging.format);

    tracing::info!("Starting inventory service...");
    tracing::info!("Server config: {}:{}", settings.server.host, settings.server.port);

    let db = create_connection_pool(&settings.database).await?;
    tracing::info!("Database connection pool created");

    let db = Arc::new(db);
    let app = create_router(db.clone());

    let addr = format!("{}:{}", settings.server.host, settings.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("Server shutdown complete");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Received Ctrl+C signal");
        },
        _ = terminate => {
            tracing::info!("Received SIGTERM signal");
        },
    }
}
