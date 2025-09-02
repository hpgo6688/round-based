//! WebSocket server implementation for round-based MPC protocols
//!
//! This module provides a centralized WebSocket server that coordinates all parties
//! in an MPC protocol execution.

extern crate std;
use alloc::sync::Arc;
use alloc::{string::String, vec::Vec, format};
use crate::alloc::string::ToString;
use core::sync::atomic::{AtomicU64, Ordering};
use std::collections::HashMap;  
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{mpsc},
};
use tokio_tungstenite::{
    accept_async,
    tungstenite::{Message},
};
use futures_util::{StreamExt, sink::SinkExt}; 

use crate::delivery::{MessageDestination};
use crate::{PartyIndex};

use super::{WebSocketMessage, WebSocketError};

/// WebSocket server for coordinating MPC parties
pub struct WebSocketServer {
    addr: String,
    total_parties: u16,
    connections: HashMap<PartyIndex, WebSocketConnection>,
    message_id_counter: Arc<AtomicU64>,
}

/// WebSocket connection wrapper
#[derive(Clone)]
struct WebSocketConnection {
    sender: mpsc::Sender<Message>,
    party_id: PartyIndex,
}

impl WebSocketServer {
    /// Creates a new WebSocket server
    pub async fn new(addr: &str, total_parties: u16) -> Result<Self, WebSocketError> {
        Ok(Self {
            addr: String::from(addr),
            total_parties,
            connections: HashMap::new(),
            message_id_counter: Arc::new(AtomicU64::new(0)), 
        })
    }

    /// Runs the server and accepts connections
    pub async fn run(&mut self) -> Result<(), WebSocketError> {
        let listener = TcpListener::bind(&self.addr)
            .await
            .map_err(|e| WebSocketError::ConnectionError(format!("Failed to bind: {}", e)))?;

        std::println!("WebSocket server listening on {}", self.addr);

        while let Ok((stream, addr)) = listener.accept().await {
            std::println!("New connection from {}", addr);
            
            let server_handle = self.clone_handle();
            tokio::spawn(async move {
                if let Err(e) = Self::handle_connection(stream, server_handle).await {
                    std::println!("Connection error: {:?}", e);
                }
            });
        }

        Ok(())
    }

    /// Handles a single WebSocket connection
    async fn handle_connection(
        stream: TcpStream,
        mut server_handle: WebSocketServerHandle,
    ) -> Result<(), WebSocketError> {
        let ws_stream = accept_async(stream)
            .await
            .map_err(|e| WebSocketError::ConnectionError(format!("WebSocket handshake failed: {}", e)))?;

        let (mut write, mut read) = ws_stream.split();
        let (tx, mut rx) = mpsc::channel(100);

        // Handle incoming messages from this connection
        let mut party_id = None;
        
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    let ws_message: WebSocketMessage<serde_json::Value> = serde_json::from_str(&text)
                        .map_err(|e| WebSocketError::DeserializationError(e.to_string()))?;

                    match ws_message {
                        WebSocketMessage::Register { party_id: id, total_parties } => {
                            std::println!("Received registration from party {} (total parties: {})", id, total_parties);
                            if party_id.is_none() {
                                party_id = Some(id);
                                server_handle.register_party(id, tx.clone()).await?;
                                std::println!("Party {} registered successfully", id);
                            }
                        }
                        WebSocketMessage::ProtocolMessage { party_id: sender_id, message, recipient } => {
                            std::println!("Received protocol message from party {} to {:?}", sender_id, recipient);
                            if let Some(id) = party_id {
                                if id == sender_id {
                                    server_handle.broadcast_message(sender_id, message, recipient).await?;
                                    std::println!("Broadcasted message from party {}", sender_id);
                                }
                            }
                        }
                        WebSocketMessage::Heartbeat { party_id: id } => {
                            std::println!("Received heartbeat from party {}", id);
                            // Send heartbeat response
                            let heartbeat: WebSocketMessage<serde_json::Value> = WebSocketMessage::Heartbeat { party_id: id };
                            let heartbeat_json = serde_json::to_string(&heartbeat)
                                .map_err(|e| WebSocketError::SerializationError(e.to_string()))?;
                            write.send(Message::Text(heartbeat_json)).await
                                .map_err(|e| WebSocketError::ConnectionError(e.to_string()))?;
                        }
                    }
                }
                Ok(Message::Close(frame)) => {
                    if let Some(id) = party_id {
                        server_handle.unregister_party(id).await;
                        // Party id disconnected
                    }
                    break;
                }
                Ok(_) => {} // Ignore other message types
                Err(e) => {
                    // WebSocket error: e
                    break;
                }
            }
        }

        Ok(())
    }

    /// Clones the server handle for use in connection handlers
    fn clone_handle(&self) -> WebSocketServerHandle {
        WebSocketServerHandle {
            total_parties: self.total_parties,
            connections: self.connections.clone(),
            message_id_counter: self.message_id_counter.clone(), // ✅ Arc 可 clone
        }
    }
}

/// Handle for the WebSocket server used in connection handlers
#[derive(Clone)]
struct WebSocketServerHandle {
    total_parties: u16,
    connections: HashMap<PartyIndex, WebSocketConnection>,
    message_id_counter:  Arc<AtomicU64>,
}

impl WebSocketServerHandle {
    /// Registers a new party
    async fn register_party(
        &mut self,
        party_id: PartyIndex,
        sender: mpsc::Sender<Message>,
    ) -> Result<(), WebSocketError> {
        if party_id >= self.total_parties {
            return Err(WebSocketError::UnknownParty(party_id));
        }

        self.connections.insert(party_id, WebSocketConnection {
            sender,
            party_id,
        });

        Ok(())
    }

    /// Unregisters a party
    async fn unregister_party(&mut self, party_id: PartyIndex) {
        self.connections.remove(&party_id);
    }

    /// Broadcasts a message to the appropriate parties
    async fn broadcast_message(
        &mut self,
        sender_id: PartyIndex,
        message: serde_json::Value,
        recipient: MessageDestination,
    ) -> Result<(), WebSocketError> {
        let msg_id = self.message_id_counter.fetch_add(1, Ordering::Relaxed);
    
        match recipient {
            MessageDestination::AllParties => {
                let mut disconnected_parties = Vec::new();
    
                for (party_id, connection) in self.connections.iter_mut() {
                    if *party_id != sender_id {
                        let ws_message = WebSocketMessage::ProtocolMessage {
                            party_id: sender_id,
                            message: message.clone(),
                            recipient: MessageDestination::AllParties,
                        };
    
                        let json = serde_json::to_string(&ws_message)
                            .map_err(|e| WebSocketError::SerializationError(format!("{}", e)))?;
    
                        if let Err(_) = connection.sender.send(Message::Text(json)).await {
                            // 标记为断开连接，稍后统一删除
                            disconnected_parties.push(*party_id);
                        }
                    }
                }
    
                // 循环结束后统一删除断开的连接，避免借用冲突
                for party_id in disconnected_parties {
                    self.connections.remove(&party_id);
                }
            }
    
            MessageDestination::OneParty(target_id) => {
                // 直接发送给目标连接
                let should_remove = if let Some(connection) = self.connections.get_mut(&target_id) {
                    let ws_message = WebSocketMessage::ProtocolMessage {
                        party_id: sender_id,
                        message,
                        recipient: MessageDestination::OneParty(target_id),
                    };
    
                    let json = serde_json::to_string(&ws_message)
                        .map_err(|e| WebSocketError::SerializationError(format!("{}", e)))?;
    
                    connection.sender.send(Message::Text(json)).await.is_err()
                } else {
                    false
                };
    
                // 如果发送失败，移除目标连接
                if should_remove {
                    self.connections.remove(&target_id);
                }
            }
        }
    
        Ok(())
    }
    
}

/// Helper function to start a WebSocket server
pub async fn start_websocket_server(addr: &str, total_parties: u16) -> Result<(), WebSocketError> {
    let mut server = WebSocketServer::new(addr, total_parties).await?;
    server.run().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_server_creation() {
        let server = WebSocketServer::new("127.0.0.1:0", 3).await;
        assert!(server.is_ok());
    }
} 