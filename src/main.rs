use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod api;
mod config;
mod error;
mod middleware;
mod pandoc;
mod router;

#[tokio::main]
async fn main() {
    // Load .env file (ignore if absent — production uses real env vars)
    dotenvy::dotenv().ok();

    // Structured logging — RUST_LOG env controls verbosity
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = config::AppConfig::from_env();
    let addr = format!("{}:{}", config.host, config.port);

    tracing::info!("Starting rust-pandoc-server on http://{}", addr);
    tracing::info!("Swagger UI available at http://{}/swagger-ui", addr);

    let app = router::build(config);
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("Failed to bind");

    axum::serve(listener, app).await.expect("Server crashed");
}
