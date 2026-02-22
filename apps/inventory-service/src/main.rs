use inventory_service::{
    api::{create_router, RouterDeps},
    auth::{LocalRs256Provider, RateLimiter},
    config::Settings,
    infrastructure::{create_connection_pool, create_redis_pool, init_tracing},
    repository::{RefreshTokenRepositoryImpl, UserRepositoryImpl},
    service::AuthService,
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

    // Create database connection pool
    let db = create_connection_pool(&settings.database).await?;
    tracing::info!("Database connection pool created");

    // Create Redis connection pool (optional, with fallback)
    let redis_pool = match create_redis_pool(&settings.redis).await {
        Ok(pool) => {
            tracing::info!("Redis connection pool created");
            Some(Arc::new(pool))
        }
        Err(e) => {
            tracing::warn!("Redis connection failed, running without Redis: {}", e);
            tracing::warn!("Token blacklisting and rate limiting will use in-memory fallback");
            None
        }
    };

    // Create auth provider
    let auth_provider = Arc::new(
        LocalRs256Provider::new(&settings.jwt, redis_pool.clone())
            .map_err(|e| anyhow::anyhow!("Failed to create auth provider: {}", e))?,
    );
    tracing::info!("Auth provider initialized (RS256)");

    // Create rate limiter
    let rate_limiter = Arc::new(RateLimiter::new(
        redis_pool,
        settings.auth.rate_limit_per_minute,
        60, // 1 minute window
    ));

    let db = Arc::new(db);

    // Ensure initial admin user exists
    if let (Some(username), Some(password)) = (
        &settings.auth.admin_username,
        &settings.auth.admin_password,
    ) {
        let user_repo = Arc::new(UserRepositoryImpl::new((*db).clone()));
        let refresh_token_repo = Arc::new(RefreshTokenRepositoryImpl::new((*db).clone()));
        let auth_service = AuthService::new(
            user_repo,
            refresh_token_repo,
            auth_provider.clone(),
            rate_limiter.clone(),
        );

        auth_service
            .ensure_admin_user(username, password)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to ensure admin user: {}", e))?;
    }

    // Create router with dependencies
    let deps = RouterDeps {
        db: db.clone(),
        auth_provider,
        rate_limiter,
    };
    let app = create_router(deps);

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
