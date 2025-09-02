# 随机生成协议库

## 概述

本库实现了一个**分布式随机数生成协议**，多个参与方协作生成共享的随机值。该协议确保没有任何单一参与方能够控制或预测最终输出，提供密码学安全保证。

## 协议设计

### 核心概念
该协议使用**承诺-揭示**模式来确保公平性并防止作弊：

1. **承诺阶段**：每个参与方生成本地随机数并对其做出承诺
2. **揭示阶段**：每个参与方揭示其随机数，所有参与方验证承诺
3. **输出生成**：最终随机数通过所有揭示值的XOR运算计算得出

### 安全特性
- **不可预测性**：在揭示阶段之前，任何参与方都无法预测最终输出
- **公平性**：所有参与方必须在任何参与方揭示之前做出承诺
- **可验证性**：可以检测并指责作弊的参与方
- **分布式信任**：不需要单一可信方

## 关键组件

### 消息类型

#### `Msg` 枚举
```rust
pub enum Msg {
    CommitMsg(CommitMsg),    // 第1轮：承诺
    DecommitMsg(DecommitMsg) // 第2轮：揭示
}
```

#### `CommitMsg` 结构体
```rust
pub struct CommitMsg {
    pub commitment: Output<Sha256>, // 本地随机数的SHA256哈希
}
```

#### `DecommitMsg` 结构体
```rust
pub struct DecommitMsg {
    pub randomness: [u8; 32], // 实际的随机字节
}
```

### 主要协议函数

#### `protocol_of_random_generation`
```rust
pub async fn protocol_of_random_generation<R, M>(
    party: M,
    i: PartyIndex,
    n: u16,
    mut rng: R,
) -> Result<[u8; 32], Error<M::ReceiveError, M::SendError>>
```

**参数：**
- `party`：用于通信的MPC参与方实例
- `i`：当前参与方索引（从0开始）
- `n`：参与方总数
- `rng`：用于生成本地随机数的随机数生成器

**返回值：**
- `Ok([u8; 32])`：成功生成的共享随机数
- `Err(Error)`：协议错误或检测到作弊

## 协议流程

### 第1轮：承诺
1. 生成32字节的本地随机数
2. 计算随机数的SHA256哈希
3. 向所有参与方广播承诺
4. 等待所有其他参与方的承诺

### 第2轮：揭示
1. 向所有参与方广播原始随机数
2. 等待所有其他参与方揭示的随机数
3. 验证每个参与方的承诺是否与其揭示的随机数匹配
4. 对所有揭示的随机数进行XOR运算产生最终输出

### 验证过程
对于每个参与方：
1. 计算其揭示随机数的SHA256哈希
2. 与其原始承诺进行比较
3. 如果检测到不匹配，将该参与方添加到有罪列表
4. 如果有任何有罪的参与方，返回包含指责信息的错误

## 错误处理

### 错误类型
```rust
pub enum Error<RecvErr, SendErr> {
    Round1Send(SendErr),           // 发送承诺失败
    Round1Receive(CompleteRoundError<RoundInputError, RecvErr>), // 接收承诺失败
    Round2Send(SendErr),           // 发送揭示失败
    Round2Receive(CompleteRoundError<RoundInputError, RecvErr>), // 接收揭示失败
    PartiesOpenedRandomnessDoesntMatchCommitment { guilty_parties: Vec<Blame> }, // 检测到作弊
}
```

### 指责结构体
```rust
pub struct Blame {
    pub guilty_party: PartyIndex,    // 作弊参与方的索引
    pub commitment_msg: MsgId,       // 其承诺消息的ID
    pub decommitment_msg: MsgId,     // 其揭示消息的ID
}
```

## 使用示例

### 基本协议执行
```rust
use random_generation_protocol::protocol_of_random_generation;

// 设置参与方和随机数生成器
let party = /* MPC参与方实例 */;
let rng = /* 随机数生成器 */;

// 执行协议
let result = protocol_of_random_generation(party, 0, 5, rng).await;

match result {
    Ok(shared_randomness) => {
        println!("生成的共享随机数: {:?}", shared_randomness);
    }
    Err(Error::PartiesOpenedRandomnessDoesntMatchCommitment { guilty_parties }) => {
        println!("检测到作弊: {:?}", guilty_parties);
    }
    Err(e) => {
        println!("协议错误: {:?}", e);
    }
}
```

## 测试

该库包含全面的测试：

### 模拟测试
- **`simulation()`**：5个参与方的同步协议模拟
- **`simulation_async()`**：异步协议模拟
- **`state_machine()`**：状态机接口测试

### 测试特性
- 验证多个参与方之间的协议正确性
- 测试错误处理和作弊检测
- 验证承诺验证逻辑
- 确保所有参与方的输出一致

## 依赖项

### 核心依赖
- `round-based`：协议执行的MPC框架
- `sha2`：承诺的密码学哈希函数
- `serde`：消息传递的序列化
- `rand_core`：随机数生成接口

### 开发依赖
- `tokio`：测试的异步运行时
- `hex`：测试输出的十六进制编码
- `rand_dev`：测试的确定性随机数生成

## 安全考虑

### 承诺方案
- 使用SHA256进行密码学承诺
- 256位安全级别
- 抗碰撞哈希函数

### 随机数质量
- 每个参与方贡献256位熵
- 最终输出结合所有参与方的熵
- XOR运算保持熵

### 攻击抵抗
- **预承诺攻击**：通过承诺阶段防止
- **后承诺攻击**：通过验证检测
- **女巫攻击**：通过参与方认证缓解（假设）

## 性能特征

### 通信复杂度
- **第1轮**：O(n) 消息（广播承诺）
- **第2轮**：O(n) 消息（广播揭示）
- **总计**：每个参与方 O(n) 消息

### 计算复杂度
- **承诺**：每个参与方 O(1) SHA256操作
- **验证**：每个参与方 O(n) SHA256操作
- **输出计算**：O(n) XOR操作

### 存储要求
- **每个参与方**：O(n) 消息存储
- **总计**：所有参与方 O(n²)

## 与round-based框架的集成

该协议展示了round-based框架的能力：

1. **消息路由**：使用`RoundsRouter`进行结构化通信
2. **状态管理**：利用框架的状态机进行协议流程
3. **错误处理**：集成框架的错误传播
4. **测试**：利用框架的模拟和测试工具

## 未来增强

潜在的改进包括：
- 基于阈值的安全性（n个参与方中t个诚实参与方）
- 具有争议解决的乐观执行
- 与VRF（可验证随机函数）的集成
- 支持不同的承诺方案
- 多个随机数生成的批处理 