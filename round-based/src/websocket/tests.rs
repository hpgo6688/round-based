//! Tests for WebSocket transport layer

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use tokio;

    #[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
    struct TestMessage {
        data: String,
        value: u32,
    }

    #[tokio::test]
    async fn test_websocket_message_serialization() {
        let message = TestMessage {
            data: "test".to_string(),
            value: 42,
        };

        let json = serde_json::to_string(&message).unwrap();
        let deserialized: TestMessage = serde_json::from_str(&json).unwrap();

        assert_eq!(message, deserialized);
    }

    #[tokio::test]
    async fn test_websocket_error_types() {
        let connection_error = WebSocketError::ConnectionError("test error".to_string());
        let serialization_error = WebSocketError::SerializationError("test error".to_string());
        let channel_error = WebSocketError::ChannelClosed;

        assert!(connection_error.to_string().contains("test error"));
        assert!(serialization_error.to_string().contains("test error"));
        assert!(channel_error.to_string().contains("Channel closed"));
    }

    #[tokio::test]
    async fn test_websocket_message_types() {
        let protocol_message = WebSocketMessage::ProtocolMessage {
            party_id: 0,
            message: TestMessage {
                data: "test".to_string(),
                value: 42,
            },
            recipient: MessageDestination::AllParties,
        };

        let register_message = WebSocketMessage::Register {
            party_id: 1,
            total_parties: 3,
        };

        let heartbeat_message = WebSocketMessage::Heartbeat {
            party_id: 2,
        };

        // Test serialization
        let protocol_json = serde_json::to_string(&protocol_message).unwrap();
        let register_json = serde_json::to_string(&register_message).unwrap();
        let heartbeat_json = serde_json::to_string(&heartbeat_message).unwrap();

        // Test deserialization
        let _protocol_deserialized: WebSocketMessage<TestMessage> = 
            serde_json::from_str(&protocol_json).unwrap();
        let _register_deserialized: WebSocketMessage<TestMessage> = 
            serde_json::from_str(&register_json).unwrap();
        let _heartbeat_deserialized: WebSocketMessage<TestMessage> = 
            serde_json::from_str(&heartbeat_json).unwrap();
    }

    #[tokio::test]
    async fn test_websocket_client_creation() {
        let client = WebSocketClient::connect("ws://127.0.0.1:8080", 0, 3).await;
        assert!(client.is_ok());

        let client = client.unwrap();
        assert_eq!(client.party_id(), 0);
        assert_eq!(client.total_parties(), 3);
    }

    #[tokio::test]
    async fn test_websocket_server_creation() {
        let server = WebSocketServer::new("127.0.0.1:0", 3).await;
        assert!(server.is_ok());
    }

    #[tokio::test]
    async fn test_websocket_delivery_creation() {
        let client = WebSocketClient::connect("ws://127.0.0.1:8080", 0, 3).await.unwrap();
        let delivery = WebSocketDelivery::new(client);
        
        // Test that we can split the delivery
        let (receive, send) = delivery.split();
        
        // These should be the correct types
        let _: WebSocketIncoming<TestMessage> = receive;
        let _: WebSocketOutgoing<TestMessage> = send;
    }

    #[tokio::test]
    async fn test_create_websocket_party() {
        let party = create_websocket_party::<TestMessage>(
            "ws://127.0.0.1:8080",
            0,
            3,
        ).await;
        
        // This should fail because there's no server running
        // but it should fail gracefully
        assert!(party.is_err());
    }
} 