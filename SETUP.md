# Synology Chat Bot - Setup Guide

## Prerequisites

- Rust toolchain (1.75+)
- Docker and Docker Compose (for deployment)
- Synology NAS with Chat package installed
- Network access between the bot server and Synology NAS

## Phase 1: Echo Bot Setup

### Step 1: Configure Environment

1. Copy the example environment file:
```bash
cd chatbot
cp .env.example .env
```

2. Edit `.env` with your configuration:
```bash
# Server Configuration
HOST=0.0.0.0
PORT=3000

# Synology Chat Configuration
SYNOLOGY_INCOMING_WEBHOOK_URL=https://your-nas:5001/webapi/entry.cgi?api=SYNO.Chat.External&method=incoming&version=2&token=YOUR_INCOMING_TOKEN
SYNOLOGY_OUTGOING_TOKEN=your-outgoing-token-here

# Logging
RUST_LOG=info,chatbot=debug
```

### Step 2: Configure Synology Chat

#### Create Incoming Webhook (Bot → Chat)

1. Open Synology Chat
2. Go to your desired channel
3. Click **Integrations** → **Add** → **Incoming Webhook**
4. Give it a name (e.g., "Financial Chatbot")
5. Copy the webhook URL
6. Paste it into `.env` as `SYNOLOGY_INCOMING_WEBHOOK_URL`

#### Create Outgoing Webhook (Chat → Bot)

1. In the same channel, click **Integrations** → **Add** → **Outgoing Webhook**
2. Set **Name**: "Financial Chatbot Listener"
3. Set **URL**: `http://YOUR_SERVER_IP:3000/webhook/synology`
   - Replace `YOUR_SERVER_IP` with your bot server's IP address
   - If running on the same machine as Synology, use the local IP
4. Generate a token (or create your own secure token)
5. Copy the token and paste it into `.env` as `SYNOLOGY_OUTGOING_TOKEN`
6. (Optional) Set a **Trigger Word**: `!bot` or `@bot`
7. Click **Save**

### Step 3: Run Locally (Development)

```bash
cd chatbot

# Run directly with cargo
cargo run

# Or run the release build
cargo run --release
```

The server will start on `http://0.0.0.0:3000`

### Step 4: Test the Bot

#### Local Testing (without Synology)

```bash
# Run the test script
./test_webhook.sh

# Or manually with curl
curl -X POST http://localhost:3000/webhook/synology \
  -H "Content-Type: application/json" \
  -d '{
    "token": "your-outgoing-token",
    "username": "testuser",
    "text": "Hello bot!"
  }'
```

#### Integration Testing (with Synology)

1. Ensure the bot is running
2. Go to your Synology Chat channel
3. Send a message: `Hello bot!` (or `!bot Hello!` if you set a trigger word)
4. The bot should respond with: `You said: Hello bot!`

### Step 5: Deploy with Docker

#### Build and Run

```bash
cd chatbot

# Build the image
docker compose build

# Start the container
docker compose up -d

# View logs
docker compose logs -f chatbot

# Stop the container
docker compose down
```

#### Verify Deployment

```bash
# Check container status
docker ps | grep shika-chatbot

# Test the webhook
./test_webhook.sh
```

### Step 6: Configure Network (if needed)

If your bot and Synology NAS are on different networks:

1. **Port Forwarding**: Forward port 3000 on your router to the bot server
2. **Firewall Rules**: Ensure port 3000 is open
3. **Reverse Proxy** (recommended):
   - Set up nginx or Caddy as a reverse proxy
   - Use HTTPS with Let's Encrypt
   - Update Synology outgoing webhook URL to use HTTPS

Example nginx configuration:
```nginx
server {
    listen 443 ssl;
    server_name chatbot.yourdomain.com;
    
    ssl_certificate /path/to/cert.pem;
    ssl_certificate_key /path/to/key.pem;
    
    location / {
        proxy_pass http://localhost:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }
}
```

## Troubleshooting

### Bot doesn't respond

1. **Check bot is running**:
   ```bash
   docker ps | grep shika-chatbot
   # or
   ps aux | grep chatbot
   ```

2. **Check logs**:
   ```bash
   docker compose logs -f chatbot
   # or check stdout if running directly
   ```

3. **Verify network connectivity**:
   ```bash
   curl http://YOUR_BOT_IP:3000/webhook/synology
   # Should return 405 Method Not Allowed (POST required)
   ```

4. **Verify tokens match**:
   - Token in `.env` must match token in Synology outgoing webhook

### Connection refused

1. **Firewall**: Check if port 3000 is open
2. **Docker network**: Ensure container is on `homedb-network`
3. **IP address**: Use correct IP (not `localhost` if on different machines)

### Invalid token errors

1. Check `.env` file has correct `SYNOLOGY_OUTGOING_TOKEN`
2. Verify token matches exactly in Synology Chat outgoing webhook
3. Restart bot after changing `.env` file

### Bot sends but Synology doesn't receive

1. **Verify incoming webhook URL**:
   ```bash
   curl -X POST "YOUR_INCOMING_WEBHOOK_URL" \
     -H "Content-Type: application/json" \
     -d '{"text": "Test message"}'
   ```

2. **Check for HTTPS certificate issues**: If using self-signed cert, you may need to disable SSL verification (not recommended for production)

## Next Steps

Phase 1 complete! ✅

Ready for **Phase 2: LLM Integration**:
- Add Ollama or OpenAI client
- Implement conversation context
- Replace echo with AI-generated responses

See [docs/architecture.md](../docs/architecture.md) for the full roadmap.
