# WebSocket MPC 协议示例

这个示例演示了如何使用 WebSocket 传输层运行 MPC 协议。

## 快速开始

### 方法1：使用脚本（推荐）

#### 使用独立终端脚本
```bash
# 运行脚本，将打开4个独立的终端窗口
./run_websocket_demo.sh
```

#### 使用tmux脚本（需要安装tmux）
```bash
# 安装tmux（如果还没有安装）
./install_tmux.sh

# 或者手动安装：
# macOS: brew install tmux
# Ubuntu/Debian: sudo apt-get install tmux

# 运行tmux脚本，将创建一个tmux会话
./run_websocket_demo_tmux.sh
```

### 方法2：手动运行

#### 运行完整示例（服务端和多个客户端在同一进程）
```bash
cargo run -- example
```

#### 单独运行服务端
```bash
cargo run -- server --addr 127.0.0.1:8080 --parties 3
```

#### 单独运行客户端（你需要开多个终端）
```bash
# 终端1
cargo run -- client --url ws://127.0.0.1:8080 --id 0 --parties 3

# 终端2
cargo run -- client --url ws://127.0.0.1:8080 --id 1 --parties 3

# 终端3
cargo run -- client --url ws://127.0.0.1:8080 --id 2 --parties 3
```

## 预期输出

当所有客户端都连接并运行协议时，你应该看到类似以下的输出：

### 服务端输出
```
Starting WebSocket server on 127.0.0.1:8080
Waiting for 3 parties to connect...
WebSocket server listening on 127.0.0.1:8080
New connection from 127.0.0.1:xxxxx
Received registration from party 0 (total parties: 3)
Party 0 registered successfully
New connection from 127.0.0.1:xxxxx
Received registration from party 1 (total parties: 3)
Party 1 registered successfully
New connection from 127.0.0.1:xxxxx
Received registration from party 2 (total parties: 3)
Party 2 registered successfully
```

### 客户端输出
```
Starting party 0 of 3
Party 0: Creating WebSocket delivery...
Party 0: WebSocket delivery created successfully
Party 0: Starting protocol execution...
Party 0: Connecting to WebSocket server...
Party 0: WebSocket connection established
Party 0: Sending registration message
Party 0: Registration message sent successfully
Party 0: Protocol completed successfully
Party 0 generated randomness: a1b2c3d4e5f6...
```

## 故障排除

如果遇到连接问题：

1. 确保服务端先启动
2. 检查端口8080是否被占用
3. 确保防火墙没有阻止连接
4. 查看调试输出来诊断问题

## 脚本说明

- `run_websocket_demo.sh`: 使用系统终端应用打开4个独立窗口
- `run_websocket_demo_tmux.sh`: 使用tmux创建4个分屏的会话
- `install_tmux.sh`: 自动安装tmux的脚本

两个脚本都会自动启动服务端和3个客户端，并等待协议完成。

## tmux 使用说明

如果使用tmux版本，以下是一些有用的命令：

- 查看所有会话：`tmux list-sessions`
- 重新连接到会话：`tmux attach-session -t mpc-demo`
- 从会话中分离：`Ctrl+B, 然后按 D`
- 关闭会话：`tmux kill-session -t mpc-demo`
- 在分屏间切换：`Ctrl+B, 然后按方向键`
