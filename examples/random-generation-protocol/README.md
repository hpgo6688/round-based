# WebSocket MPC 协议示例

这个示例演示了如何使用 WebSocket 传输层运行 MPC 协议。

## 脚本文件

- `run_websocket_demo.sh` - 使用独立终端窗口运行演示
- `run_websocket_demo_tmux.sh` - 使用tmux分屏运行演示
- `install_tmux.sh` - 自动安装tmux
- `test_scripts.sh` - 测试所有脚本是否正常工作

## 快速开始

### 测试环境
```bash
# 运行测试脚本检查环境
./test_scripts.sh
```

### 方法1：独立终端（推荐）
```bash
./run_websocket_demo.sh
```

### 方法2：tmux分屏
```bash
# 安装tmux（如果需要）
./install_tmux.sh

# 运行演示
./run_websocket_demo_tmux.sh
```

### 方法3：手动运行
```bash
# 启动服务端
cargo run -- server --addr 127.0.0.1:8080 --parties 3

# 在另外3个终端中启动客户端
cargo run -- client --url ws://127.0.0.1:8080 --id 0 --parties 3
cargo run -- client --url ws://127.0.0.1:8080 --id 1 --parties 3
cargo run -- client --url ws://127.0.0.1:8080 --id 2 --parties 3
```

## 详细文档

查看 `src/ws_example.md` 获取更详细的使用说明和故障排除信息。 