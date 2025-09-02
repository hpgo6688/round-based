# WebSocket Transport Layer for Round-Based MPC

This module provides WebSocket-based networking for MPC protocols using the round-based framework. It implements the `Delivery` trait to enable real-world network communication between parties.

## Features

- **WebSocket Server**: Centralized server that coordinates all parties
- **WebSocket Client**: Client implementation for individual parties
- **Message Serialization**: Automatic serialization/deserialization of protocol messages
- **Connection Management**: Automatic reconnection and error handling
- **Authentication**: Optional party authentication

## Usage

### Basic Setup

First, enable the WebSocket feature in your `Cargo.toml`:

```toml
[dependencies]
round-based = { version = "0.4", features = ["websocket"] }
```

### Protocol Message Requirements

Your protocol messages must implement `Serialize` and `Deserialize`:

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

### Server Implementation

```rust
use round_based::websocket::server::start_websocket_server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Start WebSocket server
    start_websocket_server("127.0.0.1:8080", 3).await?;
    Ok(())
}
```

### Client Implementation

```rust
use round_based::websocket::{create_websocket_party, WebSocketDelivery};
use round_based::MpcParty;

async fn run_protocol(party_id: u16) -> Result<(), Box<dyn std::error::Error>> {
    // Create WebSocket-based party
    let party = create_websocket_party::<Msg>(
        "ws://127.0.0.1:8080",
        party_id,
        3,
    ).await?;
    
    // Run your MPC protocol
    let result = your_protocol_function(party, party_id, 3).await;
    
    Ok(())
}
```

### Complete Example

Here's a complete example using the random generation protocol:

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
    // Create WebSocket-based party
    let party = create_websocket_party::<Msg>(server_url, party_id, total_parties).await?;
    
    // Run the protocol
    let result = protocol_of_random_generation(party, party_id, total_parties, rng).await;
    
    match result {
        Ok(randomness) => Ok(randomness),
        Err(e) => Err(format!("Protocol error: {:?}", e).into()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_addr = "127.0.0.1:8080";
    let total_parties = 3;
    
    // Start server in a separate task
    let server_handle = tokio::spawn(async move {
        start_websocket_server(server_addr, total_parties).await
    });
    
    // Wait a bit for server to start
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    
    // Start multiple clients
    let mut client_handles = Vec::new();
    
    for party_id in 0..total_parties {
        let server_url = format!("ws://{}", server_addr);
        let handle = tokio::spawn(async move {
            run_websocket_protocol(&server_url, party_id, total_parties, rng).await
        });
        client_handles.push(handle);
    }
    
    // Wait for all clients to complete
    for handle in client_handles {
        handle.await??;
    }
    
    // Shutdown server
    server_handle.abort();
    
    Ok(())
}
```

## Architecture

### WebSocket Server

The server acts as a central coordinator:

1. **Connection Management**: Accepts WebSocket connections from parties
2. **Party Registration**: Registers parties with their IDs
3. **Message Routing**: Routes messages between parties based on recipients
4. **Broadcast Support**: Handles broadcast messages to all parties
5. **P2P Support**: Handles point-to-point messages

### WebSocket Client

The client connects to the server and:

1. **Connection**: Establishes WebSocket connection to server
2. **Registration**: Registers with the server using party ID
3. **Message Handling**: Sends and receives protocol messages
4. **Error Handling**: Handles connection errors and reconnection

### Message Flow

```
Party A → WebSocket → Server → WebSocket → Party B
Party A → WebSocket → Server → WebSocket → Party C (broadcast)
```

## Error Handling

The WebSocket implementation includes comprehensive error handling:

- **Connection Errors**: Network connectivity issues
- **Serialization Errors**: Message format issues
- **Authentication Errors**: Party registration issues
- **Channel Errors**: Internal communication issues

## Security Considerations

- **Message Authentication**: Implement message signing for production use
- **Encryption**: Use WSS (WebSocket Secure) for encrypted communication
- **Party Authentication**: Verify party identities before accepting connections
- **Rate Limiting**: Implement rate limiting to prevent abuse

## Performance

- **Concurrent Connections**: Supports multiple parties simultaneously
- **Message Buffering**: Internal buffering for efficient message handling
- **Async Processing**: Non-blocking message processing
- **Memory Management**: Efficient memory usage with bounded channels

## Limitations

- **Single Point of Failure**: Server is a central point of failure
- **Network Dependency**: Requires stable network connectivity
- **Latency**: WebSocket overhead adds some latency
- **Browser Limitations**: May not work in all browser environments

## Future Enhancements

- **Distributed Server**: Multiple server instances for redundancy
- **Message Encryption**: End-to-end encryption for messages
- **Connection Pooling**: Reuse connections for better performance
- **Metrics and Monitoring**: Built-in monitoring and metrics
- **Load Balancing**: Distribute load across multiple servers 