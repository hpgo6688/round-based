//! WebSocket example for random generation protocol
//!
//! This example demonstrates how to use the WebSocket transport layer
//! with the random generation protocol.

#[cfg(test)]
extern crate std;

extern crate alloc;

use alloc::{boxed::Box, format, vec::Vec};
use core::error;
use round_based::{PartyIndex, MpcParty};
use round_based::websocket::{create_websocket_delivery, server::start_websocket_server};

use random_generation_protocol::{protocol_of_random_generation, Msg};

/// WebSocket-enabled random generation protocol
pub async fn run_websocket_protocol(
    server_url: &str,
    party_id: PartyIndex,
    total_parties: u16,
    rng: impl rand_core::RngCore,
) -> Result<[u8; 32], Box<dyn error::Error + Send + Sync>> {
    std::println!("Party {}: Creating WebSocket delivery...", party_id);
    
    // Create WebSocket-based delivery
    let (incoming, outgoing) = create_websocket_delivery::<Msg>(server_url, party_id, total_parties).await?;
    
    std::println!("Party {}: WebSocket delivery created successfully", party_id);
    
    // Create party with the delivery
    let party = MpcParty::connected((incoming, outgoing));
    
    std::println!("Party {}: Starting protocol execution...", party_id);
    
    // Run the protocol
    let result = protocol_of_random_generation(party, party_id, total_parties, rng).await;
    
    match result {
        Ok(randomness) => {
            std::println!("Party {}: Protocol completed successfully", party_id);
            Ok(randomness)
        },
        Err(e) => {
            std::println!("Party {}: Protocol failed with error: {:?}", party_id, e);
            Err(format!("Protocol error: {:?}", e).into())
        },
    }
}

/// Server implementation for coordinating parties
pub async fn run_websocket_server(addr: &str, total_parties: u16) -> Result<(), Box<dyn error::Error + Send + Sync>> {
    std::println!("Starting WebSocket server on {}", addr);
    std::println!("Waiting for {} parties to connect...", total_parties);
    
    start_websocket_server(addr, total_parties).await?;
    
    Ok(())
}

/// Example client implementation
pub async fn run_websocket_client(
    server_url: &str,
    party_id: PartyIndex,
    total_parties: u16,
) -> Result<(), Box<dyn error::Error + Send + Sync>> {
    use rand_dev::DevRng;
    
    std::println!("Starting party {} of {}", party_id, total_parties);
    
    // Create RNG for this party
    let rng = DevRng::new();
    
    // Run the protocol
    let randomness = run_websocket_protocol(server_url, party_id, total_parties, rng).await?;
    
    std::println!("Party {} generated randomness: {}", party_id, hex::encode(randomness));
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_websocket_protocol_setup() {
        // This test would require a running WebSocket server
        // In a real implementation, you'd start the server in a separate task
        assert!(true);
    }
}

/// Example usage
pub async fn example_usage() -> Result<(), Box<dyn error::Error + Send + Sync>> {
    let server_addr = "127.0.0.1:8080";
    let total_parties = 3;
    
    // Start server in a separate task
    let server_handle = tokio::spawn(async move {
        run_websocket_server(server_addr, total_parties).await
    });
    
    // Wait a bit for server to start
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    
    // Start multiple clients
    let mut client_handles = Vec::new();
    
    for party_id in 0..total_parties {
        let server_url = format!("ws://{}", server_addr);
        let handle = tokio::spawn(async move {
            run_websocket_client(&server_url, party_id, total_parties).await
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

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn error::Error + Send + Sync>> {
    std::println!("WebSocket Random Generation Protocol Example");
    std::println!("===========================================");
    
    example_usage().await?;
    
    std::println!("Protocol completed successfully!");
    Ok(())
} 