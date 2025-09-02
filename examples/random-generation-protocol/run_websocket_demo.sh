#!/bin/bash

# WebSocket MPC Demo Script
# This script opens 4 terminals and runs the server and 3 clients

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${GREEN}Starting WebSocket MPC Demo...${NC}"
echo -e "${YELLOW}This will open 4 terminals:${NC}"
echo -e "${BLUE}1. Server terminal${NC}"
echo -e "${BLUE}2. Client 0 terminal${NC}"
echo -e "${BLUE}3. Client 1 terminal${NC}"
echo -e "${BLUE}4. Client 2 terminal${NC}"
echo ""

# Get the directory of this script
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# Function to open terminal and run command
open_terminal_and_run() {
    local title="$1"
    local command="$2"
    
    if [[ "$OSTYPE" == "darwin"* ]]; then
        # macOS
        osascript -e "
        tell application \"Terminal\"
            do script \"cd '$SCRIPT_DIR' && echo '${title}' && $command\"
        end tell
        "
    elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
        # Linux with gnome-terminal
        if command -v gnome-terminal &> /dev/null; then
            gnome-terminal --title="$title" -- bash -c "cd '$SCRIPT_DIR' && echo '${title}' && $command; exec bash"
        elif command -v konsole &> /dev/null; then
            konsole --title "$title" -e bash -c "cd '$SCRIPT_DIR' && echo '${title}' && $command; exec bash"
        elif command -v xterm &> /dev/null; then
            xterm -title "$title" -e bash -c "cd '$SCRIPT_DIR' && echo '${title}' && $command; exec bash" &
        else
            echo -e "${RED}No supported terminal found. Please install gnome-terminal, konsole, or xterm.${NC}"
            exit 1
        fi
    else
        echo -e "${RED}Unsupported operating system: $OSTYPE${NC}"
        exit 1
    fi
}

# Wait a moment for terminals to open
sleep 1

# Open server terminal
echo -e "${GREEN}Opening server terminal...${NC}"
open_terminal_and_run "MPC Server" "cargo run -- server --addr 127.0.0.1:8080 --parties 3"

# Wait for server to start
echo -e "${YELLOW}Waiting 3 seconds for server to start...${NC}"
sleep 3

# Open client terminals
echo -e "${GREEN}Opening client terminals...${NC}"

open_terminal_and_run "MPC Client 0" "cargo run -- client --url ws://127.0.0.1:8080 --id 0 --parties 3"
sleep 1

open_terminal_and_run "MPC Client 1" "cargo run -- client --url ws://127.0.0.1:8080 --id 1 --parties 3"
sleep 1

open_terminal_and_run "MPC Client 2" "cargo run -- client --url ws://127.0.0.1:8080 --id 2 --parties 3"

echo -e "${GREEN}All terminals opened!${NC}"
echo -e "${YELLOW}The demo should now be running with:${NC}"
echo -e "${BLUE}- Server listening on 127.0.0.1:8080${NC}"
echo -e "${BLUE}- 3 clients connecting and running the MPC protocol${NC}"
echo ""
echo -e "${YELLOW}Watch the terminals for protocol execution logs...${NC}" 