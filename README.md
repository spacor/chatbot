# Synology Chat Bot - Phase 1: Echo Bot

A Rust-based chatbot that integrates with Synology Chat via webhooks.

## Features

- Receives messages from Synology Chat via outgoing webhooks
- Sends responses back via incoming webhooks
- Token-based authentication for security
- Echo functionality (Phase 1)

## Setup

### 1. Configure Environment Variables

Copy `.env.example` to `.env` and fill in your values:

```bash
cp .env.example .env
```

Edit `.env` with your Synology Chat webhook URLs and tokens.

### 2. Configure Synology Chat Bot

In Synology Chat:

1. **Create Incoming Webhook** (for bot → chat):
   - Go to your chat channel → Integrations → Add → Incoming Webhook
   - Copy the webhook URL
   - Set it as `SYNOLOGY_INCOMING_WEBHOOK_URL` in `.env`

2. **Create Outgoing Webhook** (for chat → bot):
   - Go to your chat channel → Integrations → Add → Outgoing Webhook
   - Set the URL to: `http://YOUR_SERVER_IP:3000/webhook/synology`
   - Generate a token and set it as `SYNOLOGY_OUTGOING_TOKEN` in `.env`
   - Optionally set a trigger word (e.g., `!bot`)

### 3. Run Locally (Development)

```bash
# From the workspace root
cd chatbot
cargo run
```

### 4. Run with Docker

```bash
# Build and run
docker compose up -d

# View logs
docker compose logs -f

# Stop
docker compose down
```

## Testing

Test the webhook endpoint with curl:

```bash
curl -X POST http://localhost:3000/webhook/synology \
  -H "Content-Type: application/json" \
  -d '{
    "token": "your-outgoing-token",
    "username": "testuser",
    "text": "Hello bot!"
  }'
```

## Architecture

- **Axum**: HTTP server framework
- **Tokio**: Async runtime
- **Reqwest**: HTTP client for Synology API
- **Dotenvy**: Environment variable loading
- **Tracing**: Structured logging

## Project Structure

```
chatbot/
├── src/
│   ├── main.rs              # Entry point, Axum server setup
│   ├── config.rs            # Configuration loading
│   └── web/
│       ├── mod.rs
│       ├── routes.rs        # Webhook handlers
│       └── synology_client.rs  # Synology Chat API client
├── Cargo.toml
├── Dockerfile
├── docker-compose.yml
└── .env.example
```

## Next Steps (Phase 2)

- LLM integration (Ollama/OpenAI)
- Conversation context management
- Multi-turn conversations
