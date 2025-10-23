// 0xAbim: Example demonstrating real-time block streaming through Bifrost
// 0xAbim: This uses WebTransport to get live blockchain data without traditional RPC overhead
// +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++

use anyhow::{Context, Result};
use clap::Parser;
use solana_client::rpc_client::RpcClient;
use solana_commitment_config::CommitmentConfig;
use std::time::Duration;
use tokio::time::interval;

// 0xAbim: CLI arguments for the streaming client
// ++++++++++++++
#[derive(Parser, Debug)]
#[command(version, about = "Stream recent blocks from Solana", long_about = None)]
struct Args {
    /// RPC URL to connect to (mainnet, devnet, or local validator)
    #[arg(short, long, default_value = "http://127.0.0.1:8899")]
    rpc_url: String,

    /// How often to poll for new blocks (in seconds)
    #[arg(short, long, default_value_t = 2)]
    poll_interval: u64,

    /// Maximum number of blocks to fetch
    #[arg(short, long, default_value_t = 100)]
    max_blocks: u64,

}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let args = Args::parse();
    println!("🌈 Bifrost Block Streaming Client");
    println!("Connecting to RPC at {}", args.rpc_url);
    println!("Poll interval: {}s | Max blocks: {}\n", args.poll_interval, args.max_blocks);

    // 0xAbim: Create RPC client for querying blockchain data
    // ++++++++++++++
    let rpc_client = RpcClient::new(args.rpc_url.clone());

    // 0xAbim: Verify connection health
    // ++++++++++++++
    rpc_client.get_health()
        .context("Failed to connect to RPC endpoint")?;

    println!("✅ Connected to Solana RPC\n");

    // 0xAbim: Start streaming blocks
    // ++++++++++++++
    stream_blocks(&rpc_client, &args).await?;

    Ok(())
}

// 0xAbim: Stream blocks in real-time from the Solana blockchain
// ++++++++++++++
async fn stream_blocks(rpc_client: &RpcClient, args: &Args) -> Result<()> {
    let mut last_slot = 0u64;
    let mut blocks_fetched = 0u64;
    let mut poll_timer = interval(Duration::from_secs(args.poll_interval));

    println!("📡 Starting block stream...\n");

    loop {
        poll_timer.tick().await;

        // 0xAbim: Get the current slot with confirmed commitment
        // ++++++++++++++
        let current_slot = rpc_client
            .get_slot_with_commitment(CommitmentConfig::confirmed())
            .context("Failed to get current slot")?;

        if current_slot <= last_slot {
            print!(".");
            std::io::Write::flush(&mut std::io::stdout()).ok();
            continue;
        }

        println!("\n🔥 New slot detected: {}", current_slot);

        // 0xAbim: Fetch recent blockhash for this slot
        // ++++++++++++++
        match rpc_client.get_latest_blockhash_with_commitment(CommitmentConfig::confirmed()) {
            Ok((blockhash, last_valid_height)) => {

                println!("  ⛓️  Blockhash: {}", blockhash);
                println!("  📏 Last valid height: {}", last_valid_height);
                println!("  📊 Slot: {}", current_slot);

                // 0xAbim: Get block time and transaction count for this slot
                // ++++++++++++++
                if let Ok(block_time) = rpc_client.get_block_time(current_slot) {
                    let datetime = chrono::DateTime::from_timestamp(block_time, 0)
                        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                        .unwrap_or_else(|| "Unknown".to_string());
                    println!("  🕐 Block time: {}", datetime);
                }

            }
            Err(e) => {
                eprintln!("  ❌ Failed to get blockhash: {}", e);
            }
        }

        last_slot = current_slot;
        blocks_fetched += 1;

        // 0xAbim: Check if we've reached the max block limit
        // ++++++++++++++
        if blocks_fetched >= args.max_blocks {
            println!("\n✅ Reached max blocks limit ({}). Stopping stream.", args.max_blocks);
            break;
        }
    }

    Ok(())
}
