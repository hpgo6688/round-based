// src/main.rs

mod ws_example;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "Random Generation Protocol")]
#[command(about = "Run the WebSocket-based MPC protocol", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the example with server and clients in one process
    Example,
    /// Run as server
    Server {
        #[arg(short, long, default_value = "127.0.0.1:8080")]
        addr: String,
        #[arg(short, long)]
        parties: u16,
    },
    /// Run as client
    Client {
        #[arg(short, long)]
        url: String,
        #[arg(short, long)]
        id: u16,
        #[arg(short, long)]
        parties: u16,
    },
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Example => {
            ws_example::example_usage().await?;
        }
        Commands::Server { addr, parties } => {
            ws_example::run_websocket_server(&addr, parties).await?;
        }
        Commands::Client { url, id, parties } => {
            ws_example::run_websocket_client(&url, id, parties).await?;
        }
    }

    Ok(())
}
