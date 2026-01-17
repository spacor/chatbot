use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{error, info, warn};

use crate::web::synology_client::SynologyClient;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub synology_client: SynologyClient,
    pub outgoing_token: String,
}

/// Synology Chat outgoing webhook payload
#[derive(Debug, Deserialize)]
pub struct SynologyWebhook {
    /// Webhook token for verification
    token: String,
    /// User ID who sent the message
    #[allow(dead_code)]
    user_id: Option<String>,
    /// Username who sent the message
    username: Option<String>,
    /// Message text
    text: String,
    /// Optional trigger word (if configured in Synology Chat)
    trigger_word: Option<String>,
}

/// Response to Synology Chat webhook
#[derive(Debug, Serialize)]
pub struct WebhookResponse {
    success: bool,
    message: Option<String>,
}

/// Handler for Synology Chat webhook
pub async fn synology_webhook(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SynologyWebhook>,
) -> Result<Json<WebhookResponse>, AppError> {
    info!(
        "Received webhook from user: {:?}, text: {}",
        payload.username, payload.text
    );
    
    // Verify token
    if payload.token != state.outgoing_token {
        warn!("Invalid webhook token received");
        return Err(AppError::Unauthorized);
    }
    
    // Remove trigger word if present
    let user_message = if let Some(trigger) = &payload.trigger_word {
        payload.text.trim_start_matches(trigger).trim()
    } else {
        payload.text.as_str()
    };
    
    // Echo the message back
    let response_text = format!("You said: {}", user_message);
    
    // Send message to Synology Chat
    if let Err(e) = state.synology_client.send_message(&response_text).await {
        error!("Failed to send message: {}", e);
        return Err(AppError::InternalError(e.to_string()));
    }
    
    Ok(Json(WebhookResponse {
        success: true,
        message: Some("Message processed".to_string()),
    }))
}

/// Application error types
#[derive(Debug)]
pub enum AppError {
    Unauthorized,
    InternalError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Invalid token".to_string()),
            AppError::InternalError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };
        
        (status, Json(WebhookResponse {
            success: false,
            message: Some(message),
        }))
        .into_response()
    }
}
