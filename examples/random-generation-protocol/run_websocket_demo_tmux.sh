#!/bin/bash

# WebSocket MPC Demo Script using tmux
# This script creates a tmux session with 4 panes for server and 3 clients

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${GREEN}Starting WebSocket MPC Demo with tmux...${NC}"
echo -e "${YELLOW}This will create a tmux session with 4 panes:${NC}"
echo -e "${BLUE}1. Server pane${NC}"
echo -e "${BLUE}2. Client 0 pane${NC}"
echo -e "${BLUE}3. Client 1 pane${NC}"
echo -e "${BLUE}4. Client 2 pane${NC}"
echo ""

# Get the directory of this script
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Check if tmux is installed
if ! command -v tmux &> /dev/null; then
    echo -e "${RED}tmux is not installed. Please install tmux first.${NC}"
    echo -e "${YELLOW}On macOS: brew install tmux${NC}"
    echo -e "${YELLOW}On Ubuntu/Debian: sudo apt-get install tmux${NC}"
    exit 1
fi

# Kill existing session if it exists
tmux kill-session -t mpc-demo 2>/dev/null

# Create new tmux session
tmux new-session -d -s mpc-demo -c "$SCRIPT_DIR"

# 创建 3 个额外 pane（共 4 个）
tmux split-window -h -t mpc-demo
tmux split-window -v -t mpc-demo
tmux split-window -v -t mpc-demo

# 自动排列为 2x2
tmux select-layout -t mpc-demo tiled

# 设置标题
tmux select-pane -t mpc-demo:0.0 -T "Server"
tmux select-pane -t mpc-demo:0.1 -T "Client 0"
tmux select-pane -t mpc-demo:0.2 -T "Client 1"
tmux select-pane -t mpc-demo:0.3 -T "Client 2"

# Send commands to each pane
echo -e "${GREEN}Starting server...${NC}"
tmux send-keys -t mpc-demo:0.0 "cargo run -- server --addr 127.0.0.1:8080 --parties 3" Enter

# Wait for server to start
echo -e "${YELLOW}Waiting 3 seconds for server to start...${NC}"
sleep 3

# Start clients
echo -e "${GREEN}Starting clients...${NC}"
tmux send-keys -t mpc-demo:0.1 "cargo run -- client --url ws://127.0.0.1:8080 --id 0 --parties 3" Enter
sleep 1
tmux send-keys -t mpc-demo:0.2 "cargo run -- client --url ws://127.0.0.1:8080 --id 1 --parties 3" Enter
sleep 1
tmux send-keys -t mpc-demo:0.3 "cargo run -- client --url ws://127.0.0.1:8080 --id 2 --parties 3" Enter

echo -e "${GREEN}tmux session 'mpc-demo' created!${NC}"
echo -e "${YELLOW}To attach to the session:${NC}"
echo -e "${BLUE}tmux attach-session -t mpc-demo${NC}"
echo ""
echo -e "${YELLOW}To detach from the session:${NC}"
echo -e "${BLUE}Ctrl+B, then D${NC}"
echo ""
echo -e "${YELLOW}To kill the session:${NC}"
echo -e "${BLUE}tmux kill-session -t mpc-demo${NC}"
echo ""

# Attach to the session
echo -e "${GREEN}Attaching to tmux session...${NC}"
tmux attach-session -t mpc-demo 