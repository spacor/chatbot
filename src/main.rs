mod config;
mod web;

use anyhow::Result;
use axum::{routing::post, Router};
use std::sync::Arc;
use tracing::{info, level_filters::LevelFilter};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use config::Config;
use web::routes::{synology_webhook, AppState};
use web::synology_client::SynologyClient;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .init();

    // Load configuration
    let config = Config::from_env()?;
    info!("Configuration loaded successfully");

    // Create Synology Chat client
    let synology_client = SynologyClient::new(config.synology_incoming_webhook_url.clone());

    // Create shared application state
    let state = Arc::new(AppState {
        synology_client,
        outgoing_token: config.synology_outgoing_token.clone(),
    });

    // Build router
    let app = Router::new()
        .route("/webhook/synology", post(synology_webhook))
        .with_state(state);

    // Start server
    let addr = format!("{}:{}", config.host, config.port);
    info!("Starting server on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
