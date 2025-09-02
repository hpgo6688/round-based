# Round-Based MPC 的 WebSocket 传输层

本模块为使用 round-based 框架的 MPC 协议提供基于 WebSocket 的网络通信。它实现了 `Delivery` trait，使参与方之间能够进行真实世界的网络通信。

## 特性

- **WebSocket 服务器**: 协调所有参与方的集中式服务器
- **WebSocket 客户端**: 单个参与方的客户端实现
- **消息序列化**: 协议消息的自动序列化/反序列化
- **连接管理**: 自动重连和错误处理
- **身份验证**: 可选的参与方身份验证

## 使用方法

### 基本设置

首先，在您的 `Cargo.toml` 中启用 WebSocket 特性：

```toml
[dependencies]
round-based = { version = "0.4", features = ["websocket"] }
```

### 协议消息要求

您的协议消息必须实现 `Serialize` 和 `Deserialize`：

```rust
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Msg {
    CommitMsg(CommitMsg),
    DecommitMsg(DecommitMsg),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CommitMsg {
    pub commitment: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DecommitMsg {
    pub randomness: Vec<u8>,
}
```

### 服务器实现

```rust
use round_based::websocket::server::start_websocket_server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 启动 WebSocket 服务器
    start_websocket_server("127.0.0.1:8080", 3).await?;
    Ok(())
}
```

### 客户端实现

```rust
use round_based::websocket::{create_websocket_party, WebSocketDelivery};
use round_based::MpcParty;

async fn run_protocol(party_id: u16) -> Result<(), Box<dyn std::error::Error>> {
    // 创建基于 WebSocket 的参与方
    let party = create_websocket_party::<Msg>(
        "ws://127.0.0.1:8080",
        party_id,
        3,
    ).await?;
    
    // 运行您的 MPC 协议
    let result = your_protocol_function(party, party_id, 3).await;
    
    Ok(())
}
```

### 完整示例

以下是使用随机生成协议的完整示例：

```rust
use round_based::{Mpc, PartyIndex};
use round_based::websocket::{WebSocketDelivery, create_websocket_party};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Msg {
    CommitMsg(CommitMsg),
    DecommitMsg(DecommitMsg),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CommitMsg {
    pub commitment: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DecommitMsg {
    pub randomness: Vec<u8>,
}

async fn run_websocket_protocol(
    server_url: &str,
    party_id: PartyIndex,
    total_parties: u16,
    rng: impl rand_core::RngCore,
) -> Result<[u8; 32], Box<dyn std::error::Error>> {
    // 创建基于 WebSocket 的参与方
    let party = create_websocket_party::<Msg>(server_url, party_id, total_parties).await?;
    
    // 运行协议
    let result = protocol_of_random_generation(party, party_id, total_parties, rng).await;
    
    match result {
        Ok(randomness) => Ok(randomness),
        Err(e) => Err(format!("协议错误: {:?}", e).into()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_addr = "127.0.0.1:8080";
    let total_parties = 3;
    
    // 在单独的任务中启动服务器
    let server_handle = tokio::spawn(async move {
        start_websocket_server(server_addr, total_parties).await
    });
    
    // 等待服务器启动
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    
    // 启动多个客户端
    let mut client_handles = Vec::new();
    
    for party_id in 0..total_parties {
        let server_url = format!("ws://{}", server_addr);
        let handle = tokio::spawn(async move {
            run_websocket_protocol(&server_url, party_id, total_parties, rng).await
        });
        client_handles.push(handle);
    }
    
    // 等待所有客户端完成
    for handle in client_handles {
        handle.await??;
    }
    
    // 关闭服务器
    server_handle.abort();
    
    Ok(())
}
```

## 架构

### WebSocket 服务器

服务器作为中央协调器：

1. **连接管理**: 接受来自参与方的 WebSocket 连接
2. **参与方注册**: 使用参与方 ID 注册参与方
3. **消息路由**: 根据接收者路由参与方之间的消息
4. **广播支持**: 处理向所有参与方的广播消息
5. **点对点支持**: 处理点对点消息

### WebSocket 客户端

客户端连接到服务器并：

1. **连接**: 建立到服务器的 WebSocket 连接
2. **注册**: 使用参与方 ID 向服务器注册
3. **消息处理**: 发送和接收协议消息
4. **错误处理**: 处理连接错误和重连

### 消息流

```
参与方 A → WebSocket → 服务器 → WebSocket → 参与方 B
参与方 A → WebSocket → 服务器 → WebSocket → 参与方 C (广播)
```

## 错误处理

WebSocket 实现包括全面的错误处理：

- **连接错误**: 网络连接问题
- **序列化错误**: 消息格式问题
- **身份验证错误**: 参与方注册问题
- **通道错误**: 内部通信问题

## 安全考虑

- **消息身份验证**: 为生产使用实现消息签名
- **加密**: 使用 WSS (WebSocket Secure) 进行加密通信
- **参与方身份验证**: 在接受连接前验证参与方身份
- **速率限制**: 实现速率限制以防止滥用

## 性能

- **并发连接**: 同时支持多个参与方
- **消息缓冲**: 内部缓冲以高效处理消息
- **异步处理**: 非阻塞消息处理
- **内存管理**: 使用有界通道的高效内存使用

## 限制

- **单点故障**: 服务器是中央故障点
- **网络依赖**: 需要稳定的网络连接
- **延迟**: WebSocket 开销增加了一些延迟
- **浏览器限制**: 可能无法在所有浏览器环境中工作

## 未来增强

- **分布式服务器**: 多个服务器实例以实现冗余
- **消息加密**: 消息的端到端加密
- **连接池**: 重用连接以获得更好的性能
- **指标和监控**: 内置监控和指标
- **负载均衡**: 在多个服务器之间分配负载

## 与现有传输层的比较

### 与模拟 (`sim` 模块) 相比
- **模拟**: 内存中，单进程，用于测试
- **WebSocket**: 真实网络，分布式，用于生产

### 与状态机 (`state_machine` 模块) 相比
- **状态机**: 同步 API，用于与同步系统集成
- **WebSocket**: 异步 API，用于实时网络通信

## 最佳实践

### 开发阶段
1. **使用模拟**: 在开发阶段使用 `sim` 模块进行快速测试
2. **逐步迁移**: 从模拟环境逐步迁移到 WebSocket
3. **错误处理**: 实现全面的错误处理和重试逻辑

### 生产部署
1. **安全配置**: 启用 WSS 和消息签名
2. **监控**: 实施连接和性能监控
3. **负载测试**: 在生产部署前进行负载测试
4. **备份策略**: 实施服务器备份和故障转移

## 故障排除

### 常见问题

1. **连接失败**
   - 检查服务器地址和端口
   - 验证防火墙设置
   - 确认网络连接

2. **消息丢失**
   - 检查消息序列化格式
   - 验证参与方注册
   - 查看服务器日志

3. **性能问题**
   - 调整消息缓冲区大小
   - 优化消息序列化
   - 考虑使用连接池

### 调试技巧

1. **启用日志**: 使用 `tracing` 启用详细日志
2. **消息检查**: 验证消息格式和内容
3. **网络监控**: 使用网络工具监控连接
4. **性能分析**: 使用性能分析工具识别瓶颈

## 贡献

欢迎为 WebSocket 模块做出贡献！请确保：

1. 遵循现有的代码风格
2. 添加适当的测试
3. 更新文档
4. 提交清晰的提交信息

## 许可证

本模块遵循与 round-based 框架相同的许可证。 