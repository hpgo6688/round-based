#!/bin/bash

# Test script for WebSocket MPC Demo scripts
# This script tests that all the demo scripts are working correctly

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${GREEN}Testing WebSocket MPC Demo Scripts...${NC}"
echo ""

# Test 1: Check if all scripts exist and are executable
echo -e "${YELLOW}Test 1: Checking script files...${NC}"
scripts=("run_websocket_demo.sh" "run_websocket_demo_tmux.sh" "install_tmux.sh")
all_exist=true

for script in "${scripts[@]}"; do
    if [[ -f "$script" && -x "$script" ]]; then
        echo -e "${GREEN}✓ $script exists and is executable${NC}"
    else
        echo -e "${RED}✗ $script missing or not executable${NC}"
        all_exist=false
    fi
done

if [[ "$all_exist" == true ]]; then
    echo -e "${GREEN}✓ All script files are present and executable${NC}"
else
    echo -e "${RED}✗ Some script files are missing or not executable${NC}"
    exit 1
fi

echo ""

# Test 2: Check if cargo is available
echo -e "${YELLOW}Test 2: Checking cargo availability...${NC}"
if command -v cargo &> /dev/null; then
    echo -e "${GREEN}✓ cargo is available${NC}"
else
    echo -e "${RED}✗ cargo is not available${NC}"
    exit 1
fi

echo ""

# Test 3: Check if the project compiles
echo -e "${YELLOW}Test 3: Checking project compilation...${NC}"
if cargo check --quiet; then
    echo -e "${GREEN}✓ Project compiles successfully${NC}"
else
    echo -e "${RED}✗ Project compilation failed${NC}"
    exit 1
fi

echo ""

# Test 4: Check if tmux is available (optional)
echo -e "${YELLOW}Test 4: Checking tmux availability...${NC}"
if command -v tmux &> /dev/null; then
    echo -e "${GREEN}✓ tmux is available${NC}"
    tmux_available=true
else
    echo -e "${YELLOW}⚠ tmux is not available (tmux demo won't work)${NC}"
    echo -e "${BLUE}  You can install it with: ./install_tmux.sh${NC}"
    tmux_available=false
fi

echo ""

# Test 5: Check if port 8080 is available
echo -e "${YELLOW}Test 5: Checking port 8080 availability...${NC}"
if lsof -i :8080 &> /dev/null; then
    echo -e "${YELLOW}⚠ Port 8080 is in use${NC}"
    echo -e "${BLUE}  You may need to stop other services using this port${NC}"
else
    echo -e "${GREEN}✓ Port 8080 is available${NC}"
fi

echo ""

# Summary
echo -e "${GREEN}=== Test Summary ===${NC}"
echo -e "${GREEN}✓ All script files are present and executable${NC}"
echo -e "${GREEN}✓ cargo is available${NC}"
echo -e "${GREEN}✓ Project compiles successfully${NC}"

if [[ "$tmux_available" == true ]]; then
    echo -e "${GREEN}✓ tmux is available${NC}"
    echo -e "${BLUE}  You can run: ./run_websocket_demo_tmux.sh${NC}"
else
    echo -e "${YELLOW}⚠ tmux is not available${NC}"
    echo -e "${BLUE}  You can install it with: ./install_tmux.sh${NC}"
fi

echo -e "${BLUE}  You can run: ./run_websocket_demo.sh${NC}"
echo ""
echo -e "${GREEN}All tests passed! You can now run the demo scripts.${NC}" 