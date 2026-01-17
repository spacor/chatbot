use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// Server host address
    #[serde(default = "default_host")]
    pub host: String,
    
    /// Server port
    #[serde(default = "default_port")]
    pub port: u16,
    
    /// Synology Chat incoming webhook URL (bot sends messages TO chat)
    pub synology_incoming_webhook_url: String,
    
    /// Token to verify Synology outgoing webhook requests (chat sends TO bot)
    pub synology_outgoing_token: String,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    3000
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok(); // Load .env file if it exists
        
        let host = std::env::var("HOST").unwrap_or_else(|_| default_host());
        let port = std::env::var("PORT")
            .unwrap_or_else(|_| default_port().to_string())
            .parse()?;
        
        let synology_incoming_webhook_url = std::env::var("SYNOLOGY_INCOMING_WEBHOOK_URL")
            .expect("SYNOLOGY_INCOMING_WEBHOOK_URL must be set");
        
        let synology_outgoing_token = std::env::var("SYNOLOGY_OUTGOING_TOKEN")
            .expect("SYNOLOGY_OUTGOING_TOKEN must be set");
        
        Ok(Config {
            host,
            port,
            synology_incoming_webhook_url,
            synology_outgoing_token,
        })
    }
}
