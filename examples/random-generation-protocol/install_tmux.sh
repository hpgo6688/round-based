#!/bin/bash

# Install tmux script for WebSocket MPC Demo
# This script installs tmux on different platforms

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${GREEN}Installing tmux for WebSocket MPC Demo...${NC}"

# Detect operating system
if [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS
    echo -e "${YELLOW}Detected macOS${NC}"
    if command -v brew &> /dev/null; then
        echo -e "${GREEN}Installing tmux with Homebrew...${NC}"
        brew install tmux
    else
        echo -e "${RED}Homebrew not found. Please install Homebrew first:${NC}"
        echo -e "${BLUE}/bin/bash -c \"\$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"${NC}"
        exit 1
    fi
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    # Linux
    echo -e "${YELLOW}Detected Linux${NC}"
    if command -v apt-get &> /dev/null; then
        # Debian/Ubuntu
        echo -e "${GREEN}Installing tmux with apt-get...${NC}"
        sudo apt-get update
        sudo apt-get install -y tmux
    elif command -v yum &> /dev/null; then
        # CentOS/RHEL
        echo -e "${GREEN}Installing tmux with yum...${NC}"
        sudo yum install -y tmux
    elif command -v dnf &> /dev/null; then
        # Fedora
        echo -e "${GREEN}Installing tmux with dnf...${NC}"
        sudo dnf install -y tmux
    else
        echo -e "${RED}Unsupported Linux distribution. Please install tmux manually.${NC}"
        exit 1
    fi
else
    echo -e "${RED}Unsupported operating system: $OSTYPE${NC}"
    echo -e "${YELLOW}Please install tmux manually for your system.${NC}"
    exit 1
fi

# Verify installation
if command -v tmux &> /dev/null; then
    echo -e "${GREEN}tmux installed successfully!${NC}"
    echo -e "${YELLOW}You can now run the tmux demo script:${NC}"
    echo -e "${BLUE}./run_websocket_demo_tmux.sh${NC}"
else
    echo -e "${RED}tmux installation failed.${NC}"
    exit 1
fi 