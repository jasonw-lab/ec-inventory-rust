use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

pub fn init_tracing(log_level: &str, format: &str) {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(log_level));

    let registry = tracing_subscriber::registry().with(env_filter);

    match format {
        "json" => {
            registry
                .with(fmt::layer().json().with_current_span(true))
                .init();
        }
        _ => {
            registry.with(fmt::layer()).init();
        }
    }

    tracing::info!("Tracing initialized with level: {}, format: {}", log_level, format);
}
