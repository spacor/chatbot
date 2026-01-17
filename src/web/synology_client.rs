use anyhow::{Context, Result};
use reqwest::Client;
use serde::Serialize;
use tracing::info;

#[derive(Debug, Serialize)]
struct SynologyMessage {
    text: String,
}

/// Client for sending messages to Synology Chat via incoming webhook
#[derive(Clone)]
pub struct SynologyClient {
    client: Client,
    webhook_url: String,
}

impl SynologyClient {
    /// Create a new Synology Chat client
    pub fn new(webhook_url: String) -> Self {
        Self {
            client: Client::new(),
            webhook_url,
        }
    }
    
    /// Send a text message to Synology Chat
    pub async fn send_message(&self, text: impl Into<String>) -> Result<()> {
        let text = text.into();
        info!("Sending message to Synology Chat: {}", text);
        
        let message = SynologyMessage { text };
        
        let response = self.client
            .post(&self.webhook_url)
            .json(&message)
            .send()
            .await
            .context("Failed to send message to Synology Chat")?;
        
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!(
                "Synology Chat webhook returned error: {} - {}",
                status,
                body
            );
        }
        
        info!("Message sent successfully");
        Ok(())
    }
}
