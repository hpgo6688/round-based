//! WebSocket transport layer for round-based MPC protocols
//!
//! This module provides WebSocket-based networking for MPC protocols using the round-based framework.
//! It implements the `Delivery` trait to enable real-world network communication between parties.
//!
//! ## Features
//!
//! * **WebSocket Server**: Centralized server that coordinates all parties
//! * **WebSocket Client**: Client implementation for individual parties
//! * **Message Serialization**: Automatic serialization/deserialization of protocol messages
//! * **Connection Management**: Automatic reconnection and error handling
//! * **Authentication**: Optional party authentication
//!
//! ## Example
//!
//! ```rust,no_run
//! use round_based::{Mpc, PartyIndex};
//! use round_based::websocket::{WebSocketDelivery, WebSocketServer, WebSocketClient};
//! use serde::{Serialize, Deserialize};
//!
//! #[derive(Serialize, Deserialize, Clone, Debug)]
//! pub enum Msg {
//!     CommitMsg(CommitMsg),
//!     DecommitMsg(DecommitMsg),
//! }
//!
//! #[derive(Serialize, Deserialize, Clone, Debug)]
//! pub struct CommitMsg {
//!     pub commitment: String,
//! }
//!
//! #[derive(Serialize, Deserialize, Clone, Debug)]
//! pub struct DecommitMsg {
//!     pub randomness: Vec<u8>,
//! }
//!
//! async fn run_server() {
//!     let server = WebSocketServer::new("127.0.0.1:8080", 3).await.unwrap();
//!     server.run().await;
//! }
//!
//! async fn run_client(party_id: u16) {
//!     let client = WebSocketClient::connect(
//!         "ws://127.0.0.1:8080",
//!         party_id,
//!         3,
//!     ).await.unwrap();
//!     
//!     let delivery = WebSocketDelivery::new(client);
//!     let party = round_based::MpcParty::connected(delivery);
//!     
//!     // Run your MPC protocol here
//!     let result = protocol_of_random_generation(party, party_id, 3).await;
//! }
//! ```

extern crate std;

use std::sync::Arc;
use std::collections::VecDeque;
use std::pin::Pin;
use std::task::{Context, Poll};

use alloc::string::{String, ToString};
use futures::{Sink, SinkExt, Stream, StreamExt};
use futures::channel::mpsc::{channel, Sender, Receiver};

use serde::{Serialize, Deserialize};
use tokio_tungstenite::{connect_async, tungstenite::Message};

use crate::delivery::{Incoming, Outgoing, MessageDestination, MessageType, PartyIndex};

/// WebSocket-compatible outgoing sink
pub struct WebSocketOutgoing<M> {
    sender: Sender<Outgoing<M>>,
}

impl<M> Sink<Outgoing<M>> for WebSocketOutgoing<M>
where
    M: Serialize + Clone + Send + Unpin + 'static,
{
    type Error = WebSocketError;

    fn poll_ready(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(())) // Always ready
    }

    fn start_send(mut self: Pin<&mut Self>, item: Outgoing<M>) -> Result<(), Self::Error> {
        self.sender.try_send(item).map_err(|_| WebSocketError::ChannelClosed)
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn poll_close(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }
}

/// WebSocket-compatible incoming stream
pub struct WebSocketIncoming<M> {
    receiver: Receiver<Incoming<M>>,
    buffer: VecDeque<Incoming<M>>,
}

impl<M> Stream for WebSocketIncoming<M>
where
    M: for<'de> Deserialize<'de> + Clone + Send + Unpin + 'static,
{
    type Item = Result<Incoming<M>, WebSocketError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if let Some(msg) = self.buffer.pop_front() {
            return Poll::Ready(Some(Ok(msg)));
        }

        match self.receiver.poll_next_unpin(cx) {
            Poll::Ready(Some(msg)) => Poll::Ready(Some(Ok(msg))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

/// WebSocket client for connecting to the MPC server
#[derive(Debug)]
pub struct WebSocketClient {
    /// WebSocket server URL
    url: String,
    /// Party identifier
    party_id: PartyIndex,
    /// Total number of parties in the protocol
    total_parties: u16,
}

impl WebSocketClient {
    /// Connect to a WebSocket server with the given party configuration
    pub async fn connect(url: &str, party_id: PartyIndex, total_parties: u16) -> Result<Self, WebSocketError> {
        Ok(Self {
            url: url.to_string(),
            party_id,
            total_parties,
        })
    }

    /// Get the party identifier
    pub fn party_id(&self) -> PartyIndex {
        self.party_id
    }

    /// Get the total number of parties
    pub fn total_parties(&self) -> u16 {
        self.total_parties
    }

    /// Get the WebSocket server URL
    pub fn url(&self) -> &str {
        &self.url
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "MessageDestination")]
enum MessageDestinationDef {
    AllParties,
    OneParty(PartyIndex),
}

/// WebSocket message types for MPC protocol communication
#[derive(Serialize, Deserialize)]
pub enum WebSocketMessage<M> {
    /// Protocol message sent between parties
    ProtocolMessage {
        /// Sender party identifier
        party_id: PartyIndex,
        /// The actual protocol message
        message: M,
        /// Message destination (broadcast or specific party)
        #[serde(with = "MessageDestinationDef")]
        recipient: MessageDestination,
    },
    /// Heartbeat message to maintain connection
    Heartbeat {
        /// Party identifier sending the heartbeat
        party_id: PartyIndex,
    },
    /// Registration message for party connection
    Register {
        /// Party identifier
        party_id: PartyIndex,
        /// Total number of parties in the protocol
        total_parties: u16,
    },
}

/// WebSocket communication errors
#[derive(Debug, thiserror::Error)]
pub enum WebSocketError {
    /// WebSocket connection failed
    #[error("WebSocket connection error: {0}")]
    ConnectionError(String),
    /// Message serialization failed
    #[error("Serialization error: {0}")]
    SerializationError(String),
    /// Message deserialization failed
    #[error("Deserialization error: {0}")]
    DeserializationError(String),
    /// Internal channel communication failed
    #[error("Channel closed")]
    ChannelClosed,
    /// Unknown party error
    #[error("Unknown party: {0}")]
    UnknownParty(PartyIndex),
}

/// 创建 incoming/outgoing，可用于 MpcParty::connected((incoming, outgoing))
pub async fn create_websocket_delivery<M>(
    server_url: &str,
    party_id: PartyIndex,
    total_parties: u16,
) -> Result<(WebSocketIncoming<M>, WebSocketOutgoing<M>), WebSocketError>
where
    M: Serialize + for<'de> Deserialize<'de> + Clone + Send + Unpin + 'static,
{
    let client = Arc::new(WebSocketClient::connect(server_url, party_id, total_parties).await?);
    let (outgoing_tx, mut outgoing_rx) = channel::<Outgoing<M>>(100);
    let (incoming_tx, incoming_rx) = channel::<Incoming<M>>(100);

    let incoming = WebSocketIncoming {
        receiver: incoming_rx,
        buffer: VecDeque::new(),
    };

    let outgoing = WebSocketOutgoing {
        sender: outgoing_tx,
    };

    let client_clone = Arc::clone(&client);
    tokio::spawn(async move {
        if let Err(e) = handle_websocket_communication(client_clone, incoming_tx, &mut outgoing_rx).await {
             std::eprintln!("WebSocket error: {:?}", e);

        }
    });

    Ok((incoming, outgoing))
}

async fn handle_websocket_communication<M>(
    client: Arc<WebSocketClient>,
    incoming_tx: Sender<Incoming<M>>,
    outgoing_rx: &mut Receiver<Outgoing<M>>,
) -> Result<(), WebSocketError>
where
    M: Serialize + for<'de> Deserialize<'de> + Clone + Send + Unpin + 'static,
{
    std::println!("Party {}: Connecting to WebSocket server...", client.party_id());
    
    let (ws_stream, _) = connect_async(client.url())
        .await
        .map_err(|e| WebSocketError::ConnectionError(e.to_string()))?;

    std::println!("Party {}: WebSocket connection established", client.party_id());

    let (mut write, mut read) = ws_stream.split();

    // 发送注册信息
    let register: WebSocketMessage<M> = WebSocketMessage::Register {
        party_id: client.party_id(),
        total_parties: client.total_parties(),
    };
    let register_json = serde_json::to_string(&register)
        .map_err(|e| WebSocketError::SerializationError(e.to_string()))?;
    
    std::println!("Party {}: Sending registration message", client.party_id());
    write.send(Message::Text(register_json)).await
        .map_err(|e| WebSocketError::ConnectionError(e.to_string()))?;

    std::println!("Party {}: Registration message sent successfully", client.party_id());

    let mut next_id = 0u64;

    loop {
        tokio::select! {
            ws_msg = read.next() => {
                match ws_msg {
                    Some(Ok(Message::Text(text))) => {
                        std::println!("Party {}: Received message: {}", client.party_id(), text);
                        let parsed: WebSocketMessage<M> = serde_json::from_str(&text)
                            .map_err(|e| WebSocketError::DeserializationError(e.to_string()))?;

                        if let WebSocketMessage::ProtocolMessage { party_id, message, recipient } = parsed {
                            let incoming = Incoming {
                                id: next_id,
                                sender: party_id,
                                msg_type: match recipient {
                                    MessageDestination::AllParties => MessageType::Broadcast,
                                    MessageDestination::OneParty(_) => MessageType::P2P,
                                },
                                msg: message,
                            };
                            next_id += 1;
                            incoming_tx.clone().try_send(incoming).map_err(|_| WebSocketError::ChannelClosed)?;
                            std::println!("Party {}: Forwarded protocol message", client.party_id());
                        }
                    }
                    Some(Ok(_)) => {}
                    Some(Err(e)) => {
                        std::println!("Party {}: WebSocket error: {:?}", client.party_id(), e);
                        return Err(WebSocketError::ConnectionError(e.to_string()));
                    }
                    None => {
                        std::println!("Party {}: WebSocket connection closed", client.party_id());
                        return Err(WebSocketError::ConnectionError("WebSocket closed".to_string()));
                    }
                }
            }

            Some(outgoing) = outgoing_rx.next() => {
                std::println!("Party {}: Sending protocol message", client.party_id());
                let msg = WebSocketMessage::ProtocolMessage {
                    party_id: client.party_id(),
                    message: outgoing.msg,
                    recipient: outgoing.recipient,
                };

                let json = serde_json::to_string(&msg)
                    .map_err(|e| WebSocketError::SerializationError(e.to_string()))?;

                write.send(Message::Text(json)).await
                    .map_err(|e| WebSocketError::ConnectionError(e.to_string()))?;
                std::println!("Party {}: Protocol message sent successfully", client.party_id());
            }
        }
    }
}

pub mod server;
