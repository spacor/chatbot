#!/bin/bash
# Test script for Synology Chat webhook

# Configuration
HOST="${HOST:-localhost}"
PORT="${PORT:-3000}"
TOKEN="${SYNOLOGY_OUTGOING_TOKEN:-test-token-123}"

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${YELLOW}Testing Synology Chat Webhook Endpoint${NC}"
echo "Target: http://${HOST}:${PORT}/webhook/synology"
echo ""

# Test 1: Valid webhook request
echo -e "${YELLOW}Test 1: Valid webhook request${NC}"
response=$(curl -s -w "\n%{http_code}" -X POST "http://${HOST}:${PORT}/webhook/synology" \
  -H "Content-Type: application/json" \
  -d "{
    \"token\": \"${TOKEN}\",
    \"username\": \"testuser\",
    \"text\": \"Hello bot!\"
  }")

body=$(echo "$response" | head -n -1)
status=$(echo "$response" | tail -n 1)

if [ "$status" = "200" ]; then
    echo -e "${GREEN}✓ Status: $status${NC}"
    echo "Response: $body"
else
    echo -e "${RED}✗ Status: $status${NC}"
    echo "Response: $body"
fi
echo ""

# Test 2: Invalid token
echo -e "${YELLOW}Test 2: Invalid token (should fail)${NC}"
response=$(curl -s -w "\n%{http_code}" -X POST "http://${HOST}:${PORT}/webhook/synology" \
  -H "Content-Type: application/json" \
  -d "{
    \"token\": \"wrong-token\",
    \"username\": \"testuser\",
    \"text\": \"Hello bot!\"
  }")

body=$(echo "$response" | head -n -1)
status=$(echo "$response" | tail -n 1)

if [ "$status" = "401" ]; then
    echo -e "${GREEN}✓ Status: $status (unauthorized as expected)${NC}"
    echo "Response: $body"
else
    echo -e "${RED}✗ Status: $status (expected 401)${NC}"
    echo "Response: $body"
fi
echo ""

# Test 3: Message with trigger word
echo -e "${YELLOW}Test 3: Message with trigger word${NC}"
response=$(curl -s -w "\n%{http_code}" -X POST "http://${HOST}:${PORT}/webhook/synology" \
  -H "Content-Type: application/json" \
  -d "{
    \"token\": \"${TOKEN}\",
    \"username\": \"testuser\",
    \"text\": \"!bot What's the weather?\",
    \"trigger_word\": \"!bot\"
  }")

body=$(echo "$response" | head -n -1)
status=$(echo "$response" | tail -n 1)

if [ "$status" = "200" ]; then
    echo -e "${GREEN}✓ Status: $status${NC}"
    echo "Response: $body"
else
    echo -e "${RED}✗ Status: $status${NC}"
    echo "Response: $body"
fi
echo ""

echo -e "${YELLOW}Testing complete!${NC}"
