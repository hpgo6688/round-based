# run 方法执行流程图

## 整体架构

```mermaid
graph TD
    A[开始: run] --> B[初始化]
    B --> C[创建消息队列]
    B --> D[设置 parties_left = 参与方数量]
    C --> E[主循环: while parties_left > 0]
    D --> E
    E --> F[轮询所有参与方: for i, party_state in parties]
    F --> G{参与方状态检查}
    G -->|Active| H[进入 this_party 循环]
    G -->|Finished| I[continue next_party]
    I --> F
    H --> J{检查 wants_one_more_msg}
    J -->|true| K{消息队列有消息?}
    J -->|false| L[调用 party.proceed]
    K -->|有消息| M[接收消息]
    K -->|无消息| N[continue next_party]
    M --> O[设置 wants_one_more_msg = false]
    O --> L
    N --> F
    L --> P{match proceed 结果}
    P -->|SendMsg| Q[发送消息到队列]
    P -->|NeedsOneMoreMessage| R[设置 wants_one_more_msg = true]
    P -->|Output| S[设置 party_state = Finished]
    P -->|Yielded| T[continue this_party]
    P -->|Error| U[返回错误]
    Q --> V[continue this_party]
    R --> V
    S --> W[parties_left -= 1]
    W --> X[continue next_party]
    T --> V
    V --> H
    X --> F
    F --> Y{所有参与方完成?}
    Y -->|否| F
    Y -->|是| Z[收集所有输出]
    Z --> AA[返回 SimResult]
    AA --> BB[结束]
    U --> BB

```

## 详细执行流程

### 1. 初始化阶段

```mermaid
graph LR
    A[run 开始] --> B[创建 MessagesQueue]
    B --> C[设置 parties_left = parties.len]
    C --> D[进入主循环: while parties_left > 0]
    
    subgraph "MessagesQueue 结构"
        E[queue: Vec VecDeque Incoming M]
        F[next_id: u64]
    end
    
    B --> E
    B --> F

```

### 2. 主循环 - 参与方轮询

```mermaid
graph TD
    A[while parties_left > 0] --> B[for i, party_state in parties]
    B --> C{party_state 类型}
    C -->|Active| D[进入 this_party 循环]
    C -->|Finished| E[continue next_party]
    E --> B
    
    D --> F{检查 wants_one_more_msg}
    F -->|true| G{消息队列有消息?}
    F -->|false| H[调用 party.proceed]
    
    G -->|有| I[接收消息]
    G -->|无| E
    I --> J[设置 wants_one_more_msg = false]
    J --> H
    
    H --> K{match proceed 结果}

```

### 2.1. 嵌套循环结构

```mermaid
graph TD
    A[while parties_left > 0] --> B[for i, party_state in parties]
    B --> C{party_state 类型}
    C -->|Active| D[this_party: loop]
    C -->|Finished| E[continue next_party]
    E --> B
    
    D --> F{检查 wants_one_more_msg}
    F -->|true| G{消息队列有消息?}
    F -->|false| H[party.proceed]
    
    G -->|有| I[接收消息]
    G -->|无| J[continue next_party]
    I --> K[设置 wants_one_more_msg = false]
    K --> H
    J --> B
    
    H --> L{match 结果}
    L -->|SendMsg| M[发送消息]
    L -->|NeedsOneMoreMessage| N[设置 wants_one_more_msg = true]
    L -->|Output| O[设置 Finished]
    L -->|Yielded| P[continue this_party]
    L -->|Error| Q[返回错误]
    
    M --> R[continue this_party]
    N --> R
    O --> S[parties_left -= 1]
    S --> T[continue next_party]
    P --> R
    R --> D
    T --> B

```

### 3. 状态机推进结果处理

```mermaid
graph TD
    A[party.proceed] --> B{match 结果}
    
    B -->|SendMsg| C[发送消息到队列]
    C --> D[continue this_party]
    
    B -->|NeedsOneMoreMessage| E[设置 wants_one_more_msg = true]
    E --> D
    
    B -->|Output| F[设置 party_state = Finished]
    F --> G[parties_left -= 1]
    G --> H[continue next_party]
    
    B -->|Yielded| I[continue this_party]
    
    B -->|Error| J[返回 SimError]
    
    D --> K[回到 this_party 循环开始]
    I --> K
    H --> L[回到 next_party 循环开始]

```

### 4. 消息处理流程

```mermaid
graph TD
    A[发送消息] --> B{消息目标类型}
    B -->|AllParties| C[广播消息]
    B -->|OneParty| D[点对点消息]
    
    C --> E[为每个其他参与方创建消息副本]
    E --> F[添加到各自的消息队列]
    
    D --> G[检查目标参与方是否存在]
    G -->|存在| H[添加到目标队列]
    G -->|不存在| I[返回 UnknownRecipient 错误]
    
    F --> J[消息处理完成]
    H --> J
```

### 5. 完成处理

```mermaid
graph TD
    A[所有参与方完成] --> B[收集输出结果]
    B --> C[遍历所有 parties]
    C --> D{party 状态}
    D -->|Active| E[unreachable! - 不应该发生]
    D -->|Finished| F[提取输出值]
    F --> G[收集到 Vec<O>]
    G --> H[包装为 SimResult]
    H --> I[返回成功结果]
```

## 关键数据结构

### Party 状态转换

```mermaid
stateDiagram-v2
    [*] --> Active
    Active --> Active : SendMsg/Yielded/NeedsOneMoreMessage
    Active --> Finished : Output
    Finished --> [*]
```

### 消息队列状态

```mermaid
graph LR
    A[参与方 0] --> B[队列 0: VecDeque<Incoming>]
    C[参与方 1] --> D[队列 1: VecDeque<Incoming>]
    E[参与方 2] --> F[队列 2: VecDeque<Incoming>]
    G[...] --> H[...]
    I[参与方 n-1] --> J[队列 n-1: VecDeque<Incoming>]
```

## 执行特点

1. **同步执行**: 整个模拟在单线程中运行
2. **轮询调度**: 公平地轮询所有参与方
3. **状态机驱动**: 每个参与方都是状态机，支持暂停/恢复
4. **消息队列**: 模拟网络通信延迟和消息传递
5. **错误传播**: 任何参与方的错误都会终止整个模拟

## 关键执行逻辑

### 嵌套循环结构
- **外层循环**: `while parties_left > 0` - 确保所有参与方都完成
- **中层循环**: `for (i, party_state) in parties` - 轮询所有参与方
- **内层循环**: `'this_party: loop` - 处理单个参与方的连续操作

### 状态转换逻辑
- **Active → Active**: 当参与方需要发送消息、等待消息或让出执行权时
- **Active → Finished**: 当参与方完成协议执行时
- **Finished**: 最终状态，不再参与调度

### 消息处理机制
- **wants_one_more_msg**: 标记参与方是否需要等待接收消息
- **消息队列**: 每个参与方有独立的消息队列
- **消息传递**: 支持点对点消息和广播消息

## 示例执行序列

```
时间线:
T1: 参与方 0 发送消息给参与方 1
T2: 参与方 1 接收消息并处理
T3: 参与方 1 发送广播消息
T4: 参与方 0 和 2 接收广播消息
T5: 参与方 0 完成协议
T6: 参与方 1 完成协议  
T7: 参与方 2 完成协议
T8: 所有参与方完成，返回结果
```
