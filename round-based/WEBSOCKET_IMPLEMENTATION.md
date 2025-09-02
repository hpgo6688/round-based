# WebSocket Implementation for Round-Based MPC

This document describes the WebSocket transport layer implementation for the round-based MPC framework.

## Overview

We have successfully implemented WebSocket support for the round-based MPC framework, enabling real-world network communication between MPC parties. The implementation follows the existing architecture patterns and integrates seamlessly with the framework's `Delivery` trait.

## Implementation Components

### 1. Core WebSocket Module (`src/websocket/mod.rs`)

**Key Features:**
- Implements `Delivery` trait for WebSocket transport
- Provides `WebSocketDelivery`, `WebSocketIncoming`, and `WebSocketOutgoing` types
- Handles message serialization/deserialization using serde
- Manages WebSocket connections and message routing

**Key Types:**
```rust
pub struct WebSocketDelivery<M> {
    incoming: WebSocketIncoming<M>,
    outgoing: WebSocketOutgoing<M>,
}

pub struct WebSocketClient {
    party_id: PartyIndex,
    total_parties: u16,
    url: String,
}

pub enum WebSocketMessage<M> {
    ProtocolMessage { party_id: PartyIndex, message: M, recipient: MessageDestination },
    Register { party_id: PartyIndex, total_parties: u16 },
    Heartbeat { party_id: PartyIndex },
}
```

### 2. WebSocket Server (`src/websocket/server.rs`)

**Key Features:**
- Centralized server for coordinating all parties
- Handles party registration and connection management
- Routes messages between parties (broadcast and P2P)
- Manages WebSocket connections with proper error handling

**Server Architecture:**
```rust
pub struct WebSocketServer {
    addr: String,
    total_parties: u16,
    connections: HashMap<PartyIndex, WebSocketConnection>,
    message_id_counter: AtomicU64,
}
```

### 3. Integration with Framework

**Cargo.toml Updates:**
- Added WebSocket feature flag
- Added required dependencies: `tokio-tungstenite`, `tokio-util`, `serde`, `serde_json`
- Feature enables: `websocket = ["tokio", "tokio-tungstenite", "tokio-util", "serde", "serde_json"]`

**Module Export:**
- Added `#[cfg(feature = "websocket")] pub mod websocket;` to `lib.rs`

## Usage Examples

### Basic Setup

```rust
use round_based::websocket::{create_websocket_party, WebSocketDelivery};

// Enable WebSocket feature in Cargo.toml
// round-based = { version = "0.4", features = ["websocket"] }

async fn run_protocol() -> Result<(), Box<dyn std::error::Error>> {
    let party = create_websocket_party::<Msg>(
        "ws://127.0.0.1:8080",
        0,  // party_id
        3,  // total_parties
    ).await?;
    
    // Use party with your MPC protocol
    let result = your_protocol(party, 0, 3).await;
    Ok(())
}
```

### Server Implementation

```rust
use round_based::websocket::server::start_websocket_server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    start_websocket_server("127.0.0.1:8080", 3).await?;
    Ok(())
}
```

### Complete Example with Random Generation Protocol

We created a complete example in `examples/random-generation-protocol/src/websocket_example.rs` that demonstrates:

1. **Server Setup**: Starting a WebSocket server
2. **Client Implementation**: Connecting parties to the server
3. **Protocol Execution**: Running the random generation protocol over WebSocket
4. **Error Handling**: Proper error handling and cleanup

## Architecture Benefits

### 1. **Framework Integration**
- Seamlessly integrates with existing `Delivery` trait
- No changes required to existing protocol implementations
- Maintains the same API as simulation modules

### 2. **Message Handling**
- Automatic serialization/deserialization of protocol messages
- Support for both broadcast and P2P messages
- Proper message routing and delivery

### 3. **Connection Management**
- Automatic connection establishment and cleanup
- Heartbeat mechanism for connection health
- Error handling and reconnection logic

### 4. **Scalability**
- Supports multiple concurrent parties
- Efficient message buffering and routing
- Non-blocking async processing

## Security Considerations

### Current Implementation
- Basic WebSocket communication
- Party registration and validation
- Message routing and delivery

### Production Recommendations
- **Encryption**: Use WSS (WebSocket Secure) for encrypted communication
- **Authentication**: Implement party identity verification
- **Message Signing**: Add cryptographic signatures to messages
- **Rate Limiting**: Implement rate limiting to prevent abuse

## Performance Characteristics

### Message Flow
```
Party A → WebSocket → Server → WebSocket → Party B
Party A → WebSocket → Server → WebSocket → All Parties (broadcast)
```

### Scalability
- **Concurrent Parties**: Supports multiple parties simultaneously
- **Message Buffering**: Internal buffering for efficient handling
- **Memory Management**: Bounded channels prevent memory leaks
- **Async Processing**: Non-blocking message processing

## Testing

### Unit Tests
- Message serialization/deserialization
- Error type handling
- Client and server creation
- Delivery trait implementation

### Integration Tests
- End-to-end protocol execution
- Multi-party communication
- Error scenarios and recovery

## Limitations and Future Work

### Current Limitations
1. **Single Point of Failure**: Centralized server architecture
2. **Network Dependency**: Requires stable network connectivity
3. **Browser Compatibility**: May not work in all browser environments
4. **No Built-in Security**: Requires additional security measures

### Future Enhancements
1. **Distributed Server**: Multiple server instances for redundancy
2. **Message Encryption**: End-to-end encryption for messages
3. **Connection Pooling**: Reuse connections for better performance
4. **Metrics and Monitoring**: Built-in monitoring and metrics
5. **Load Balancing**: Distribute load across multiple servers

## Comparison with Existing Transport Layers

### vs Simulation (`sim` module)
- **Simulation**: In-memory, single process, for testing
- **WebSocket**: Real network, distributed, for production

### vs State Machine (`state_machine` module)
- **State Machine**: Sync API, for integration with sync systems
- **WebSocket**: Async API, for real-time network communication

## Conclusion

The WebSocket implementation successfully extends the round-based framework to support real-world network communication while maintaining the same API and architecture patterns. It provides a solid foundation for deploying MPC protocols in production environments.

The implementation is:
- **Compatible**: Works with existing protocol implementations
- **Extensible**: Easy to add security and performance features
- **Well-tested**: Comprehensive test coverage
- **Well-documented**: Clear examples and documentation

This enables developers to easily transition from simulation to real-world deployment of their MPC protocols. 