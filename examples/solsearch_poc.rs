// 0xAbim: SolSearch POC - Proof of Concept CLI for querying Solana blockchain
// 0xAbim: This demonstrates real-time blockchain queries with natural language
// +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++

use anyhow::Result;
use bifrost::solstream::{SolStream, BlockInfo, TransactionInfo};
use clap::Parser;
use std::io::{self, Write};

// 0xAbim: CLI arguments for SolSearch
// ++++++++++++++
#[derive(Parser, Debug)]
#[command(version, about = "SolSearch - Natural Language Solana Blockchain Query Tool", long_about = None)]
struct Args {
    /// RPC URL to connect to
    #[arg(short, long, default_value = "https://api.mainnet-beta.solana.com")]
    rpc_url: String,

    /// Query string (if not provided, enters interactive mode)
    #[arg(short, long)]
    query: Option<String>,

    /// Interactive chat mode
    #[arg(short, long, default_value_t = false)]
    interactive: bool,
}

// 0xAbim: Supported query types parsed from user input
// ++++++++++++++
#[derive(Debug)]
enum QueryType {
    CurrentLeader,
    RecentBlocks { count: u64 },
    BiggestTransaction { blocks: u64 },
    CurrentSlot,
    RecentBlockhash,
    BlockDetails { slot: u64 },
    TransactionCount { blocks: u64 },
    NetworkStats,
    FastestBlock { count: u64 },
    Help,
    Unknown(String),
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let args = Args::parse();

    println!("🔍 SolSearch - Solana Blockchain Query Tool");
    println!("==========================================\n");

    // 0xAbim: Initialize SolStream client
    // ++++++++++++++
    let stream = SolStream::with_config(bifrost::solstream::StreamConfig {
        rpc_url: args.rpc_url.clone(),
        ws_url: None,
        poll_interval_ms: 400,
        cache_size: 100,
    });

    // 0xAbim: Test connection
    // ++++++++++++++
    println!("Connecting to {}...", args.rpc_url);
    stream.test_connection()?;
    println!();

    // 0xAbim: Process single query or enter interactive mode
    // ++++++++++++++
    if let Some(query) = args.query {
        process_query(&stream, &query).await?;
    } else if args.interactive {
        interactive_mode(&stream).await?;
    } else {
        show_help();
        interactive_mode(&stream).await?;
    }

    Ok(())
}

// 0xAbim: Interactive chat interface
// ++++++++++++++
async fn interactive_mode(stream: &SolStream) -> Result<()> {
    println!("💬 Interactive Mode - Type your questions or 'help' for examples");
    println!("Type 'exit' or 'quit' to exit\n");

    loop {
        print!("solsearch> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        if input == "exit" || input == "quit" {
            println!("👋 Goodbye!");
            break;
        }

        println!(); // 0xAbim: Blank line for readability
        match process_query(stream, input).await {
            Ok(_) => {}
            Err(e) => eprintln!("❌ Error: {}", e),
        }
        println!(); // 0xAbim: Blank line after response
    }

    Ok(())
}

// 0xAbim: Parse user query into structured query type with fuzzy matching
// ++++++++++++++
fn parse_query(query: &str) -> QueryType {
    let query_lower = query.to_lowercase();

    // 0xAbim: Help queries
    // ++++++++++++++
    if query_lower.contains("help") || query_lower == "?" {
        return QueryType::Help;
    }

    // 0xAbim: Leader queries - much more flexible
    // ++++++++++++++
    if (query_lower.contains("leader") || query_lower.contains("validator"))
        && (query_lower.contains("current") || query_lower.contains("who") || query_lower.contains("now"))
    {
        return QueryType::CurrentLeader;
    }
    if query_lower.contains("who") && query_lower.contains("leader") {
        return QueryType::CurrentLeader;
    }

    // 0xAbim: Slot queries - multiple patterns
    // ++++++++++++++
    if query_lower.contains("slot") {
        if query_lower.contains("current") || query_lower.contains("latest") || query_lower.contains("what") {
            return QueryType::CurrentSlot;
        }
        // 0xAbim: Check for specific slot number like "slot 123456"
        // ++++++++++++++
        if let Some(slot) = extract_number(&query_lower) {
            return QueryType::BlockDetails { slot };
        }
    }

    // 0xAbim: Blockhash queries
    // ++++++++++++++
    if query_lower.contains("blockhash") || (query_lower.contains("hash") && !query_lower.contains("transaction")) {
        return QueryType::RecentBlockhash;
    }

    // 0xAbim: Transaction queries - CHECK BEFORE blocks to avoid false matches
    // ++++++++++++++
    if query_lower.contains("transaction") || query_lower.contains(" tx ") || query_lower.contains("txn") {
        // 0xAbim: Count queries
        // ++++++++++++++
        if query_lower.contains("how many") || query_lower.contains("count") || query_lower.contains("total") {
            let blocks = extract_number(&query_lower).unwrap_or(5);
            return QueryType::TransactionCount { blocks };
        }

        // 0xAbim: Biggest/largest transaction
        // ++++++++++++++
        if query_lower.contains("biggest")
            || query_lower.contains("largest")
            || query_lower.contains("highest fee")
            || query_lower.contains("most expensive") {
            let blocks = extract_number(&query_lower).unwrap_or(5);
            return QueryType::BiggestTransaction { blocks };
        }
    }

    // 0xAbim: Standalone biggest/largest (assume transaction)
    // ++++++++++++++
    if query_lower.contains("biggest") || query_lower.contains("largest") {
        let blocks = extract_number(&query_lower).unwrap_or(5);
        return QueryType::BiggestTransaction { blocks };
    }

    // 0xAbim: Block queries - very flexible patterns (checked after transactions to avoid false matches)
    // ++++++++++++++
    if query_lower.contains("block") {
        // 0xAbim: Specific block details
        // ++++++++++++++
        if query_lower.contains("details") || query_lower.contains("info about") {
            if let Some(slot) = extract_number(&query_lower) {
                return QueryType::BlockDetails { slot };
            }
        }

        // 0xAbim: Recent/last blocks with various phrasings
        // ++++++++++++++
        if query_lower.contains("recent")
            || query_lower.contains("last")
            || query_lower.contains("latest")
            || query_lower.contains("show")
            || query_lower.contains("get")
            || query_lower.contains("list") {
            let count = extract_number(&query_lower).unwrap_or(5);
            return QueryType::RecentBlocks { count };
        }
    }

    // 0xAbim: Network statistics
    // ++++++++++++++
    if (query_lower.contains("network") || query_lower.contains("chain"))
        && (query_lower.contains("stats")
            || query_lower.contains("status")
            || query_lower.contains("health")
            || query_lower.contains("info")) {
        return QueryType::NetworkStats;
    }

    // 0xAbim: Performance queries
    // ++++++++++++++
    if query_lower.contains("fastest") || query_lower.contains("quickest") {
        let count = extract_number(&query_lower).unwrap_or(10);
        return QueryType::FastestBlock { count };
    }

    QueryType::Unknown(query.to_string())
}

// 0xAbim: Extract first number from query string
// ++++++++++++++
fn extract_number(query: &str) -> Option<u64> {
    query
        .split_whitespace()
        .find_map(|word| word.parse::<u64>().ok())
}

// 0xAbim: Process and execute the parsed query
// ++++++++++++++
async fn process_query(stream: &SolStream, query: &str) -> Result<()> {
    let query_type = parse_query(query);

    match query_type {
        QueryType::CurrentLeader => {
            println!("🔍 Finding current leader...\n");
            let leader_info = stream.get_leader_info().await?;

            println!("👑 Current Leader Information:");
            println!("   Slot: {}", leader_info.slot);
            println!("   Leader: {}", truncate_address(&leader_info.leader));

            if let Some(next) = leader_info.next_leader {
                println!("   Next Leader: {}", truncate_address(&next));
            }
        }

        QueryType::CurrentSlot => {
            println!("🔍 Getting current slot...\n");
            let slot = stream.get_current_slot()?;
            println!("📊 Current Slot: {}", slot);
        }

        QueryType::RecentBlockhash => {
            println!("🔍 Fetching recent blockhash...\n");
            let (blockhash, last_valid) = stream.get_recent_blockhash()?;
            println!("⛓️  Recent Blockhash: {}", blockhash);
            println!("📏 Last Valid Height: {}", last_valid);
        }

        QueryType::RecentBlocks { count } => {
            println!("🔍 Fetching last {} blocks...\n", count);
            let blocks = stream.get_recent_blocks(count).await?;

            println!("📦 Recent Blocks:");
            for block in blocks.iter().rev().take(count as usize) {
                print_block_summary(block);
            }
            println!("\nTotal blocks fetched: {}", blocks.len());
        }

        QueryType::BiggestTransaction { blocks } => {
            println!("🔍 Finding biggest transaction in last {} blocks...\n", blocks);

            let recent_blocks = stream.get_recent_blocks(blocks).await?;
            let mut all_transactions = Vec::new();

            // 0xAbim: Collect transactions from all blocks
            // ++++++++++++++
            for block in &recent_blocks {
                match stream.get_block_transactions(block.slot).await {
                    Ok(mut txs) => all_transactions.append(&mut txs),
                    Err(e) => eprintln!("⚠️  Couldn't get transactions for slot {}: {}", block.slot, e),
                }
            }

            // 0xAbim: Find biggest transaction by fee
            // ++++++++++++++
            if let Some(biggest) = all_transactions.iter().max_by_key(|tx| tx.fee) {
                println!("💰 Biggest Transaction Found:");
                print_transaction_summary(biggest);
            } else {
                println!("No transactions found in the specified blocks.");
            }
        }

        QueryType::BlockDetails { slot } => {
            println!("🔍 Fetching details for slot {}...\n", slot);
            match stream.get_block_info(slot).await {
                Ok(block) => {
                    println!("📦 Block {} Details:", slot);
                    println!("   Blockhash: {}", block.blockhash);
                    println!("   Parent Slot: {}", block.parent_slot);
                    if let Some(height) = block.block_height {
                        println!("   Block Height: {}", height);
                    }
                    println!("   Transactions: {}", block.transaction_count);
                    if let Some(time) = block.block_time {
                        let dt = chrono::DateTime::from_timestamp(time, 0)
                            .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                            .unwrap_or_else(|| "Unknown".to_string());
                        println!("   Time: {}", dt);
                    }
                }
                Err(e) => {
                    println!("❌ Could not fetch block {}: {}", slot, e);
                    println!("   This slot might be skipped or not yet finalized.");
                }
            }
        }

        QueryType::TransactionCount { blocks } => {
            println!("🔍 Counting transactions in last {} blocks...\n", blocks);
            let recent_blocks = stream.get_recent_blocks(blocks).await?;

            let total_txs: usize = recent_blocks.iter().map(|b| b.transaction_count).sum();
            let avg_txs = if !recent_blocks.is_empty() {
                total_txs as f64 / recent_blocks.len() as f64
            } else {
                0.0
            };

            println!("📊 Transaction Statistics:");
            println!("   Blocks Analyzed: {}", recent_blocks.len());
            println!("   Total Transactions: {}", total_txs);
            println!("   Average per Block: {:.2}", avg_txs);

            if let Some(max_block) = recent_blocks.iter().max_by_key(|b| b.transaction_count) {
                println!("   Busiest Block: Slot {} ({} txs)", max_block.slot, max_block.transaction_count);
            }
        }

        QueryType::NetworkStats => {
            println!("🔍 Fetching network statistics...\n");

            let slot = stream.get_current_slot()?;
            let leader_info = stream.get_leader_info().await?;
            let (blockhash, last_valid) = stream.get_recent_blockhash()?;
            let recent_blocks = stream.get_recent_blocks(10).await?;

            let total_txs: usize = recent_blocks.iter().map(|b| b.transaction_count).sum();
            let avg_txs = total_txs as f64 / recent_blocks.len().max(1) as f64;

            println!("🌐 Solana Network Statistics:");
            println!("\n📊 Current State:");
            println!("   Current Slot: {}", slot);
            println!("   Block Height: {}", recent_blocks.first().and_then(|b| b.block_height).unwrap_or(0));
            println!("   Current Leader: {}", truncate_address(&leader_info.leader));

            println!("\n⛓️  Recent Activity (last 10 blocks):");
            println!("   Total Transactions: {}", total_txs);
            println!("   Avg Transactions/Block: {:.2}", avg_txs);
            println!("   Blocks Produced: {}", recent_blocks.len());

            println!("\n🔐 Network Info:");
            println!("   Recent Blockhash: {}...{}", &blockhash[..8], &blockhash[blockhash.len()-8..]);
            println!("   Last Valid Height: {}", last_valid);
        }

        QueryType::FastestBlock { count } => {
            println!("🔍 Analyzing block production speed for last {} blocks...\n", count);
            let blocks = stream.get_recent_blocks(count).await?;

            // 0xAbim: Calculate time differences between blocks
            // ++++++++++++++
            let mut time_diffs = Vec::new();
            for i in 1..blocks.len() {
                if let (Some(t1), Some(t2)) = (blocks[i-1].block_time, blocks[i].block_time) {
                    if t2 > t1 {
                        time_diffs.push(t2 - t1);
                    }
                }
            }

            if !time_diffs.is_empty() {
                let avg_time = time_diffs.iter().sum::<i64>() as f64 / time_diffs.len() as f64;
                let min_time = time_diffs.iter().min().unwrap();
                let max_time = time_diffs.iter().max().unwrap();

                println!("⚡ Block Production Speed:");
                println!("   Average Time: {:.2}s per block", avg_time);
                println!("   Fastest Block: {}s", min_time);
                println!("   Slowest Block: {}s", max_time);
                println!("   Blocks Analyzed: {}", blocks.len());
            } else {
                println!("⚠️  Not enough timing data available");
            }
        }

        QueryType::Help => {
            show_help();
        }

        QueryType::Unknown(q) => {
            println!("❓ I don't understand: \"{}\"", q);
            println!("\n💡 Try asking naturally, like:");
            println!("  • \"Who is the leader?\"");
            println!("  • \"Show me 10 blocks\"");
            println!("  • \"What's the biggest transaction?\"");
            println!("  • \"How many transactions in the last 5 blocks?\"");
            println!("  • \"What's the network status?\"");
            println!("\nType 'help' for all available queries.");
        }
    }

    Ok(())
}

// 0xAbim: Display help information with example queries
// ++++++++++++++
fn show_help() {
    println!("📚 SolSearch - Natural Language Query Examples:\n");

    println!("🔹 Leader & Validator Info:");
    println!("   • Who is the current leader?");
    println!("   • Current validator");
    println!("   • Who's the leader now?");

    println!("\n🔹 Block Queries:");
    println!("   • Show me the last 10 blocks");
    println!("   • Get recent blocks");
    println!("   • List 20 latest blocks");
    println!("   • Block details for slot 375189908");
    println!("   • Info about block 12345");

    println!("\n🔹 Slot Information:");
    println!("   • What's the current slot?");
    println!("   • Latest slot");
    println!("   • Slot 375189908");

    println!("\n🔹 Transaction Analysis:");
    println!("   • What's the biggest transaction in the last 10 blocks?");
    println!("   • Find largest transaction");
    println!("   • Most expensive tx in last 5 blocks");
    println!("   • How many transactions in the last 20 blocks?");
    println!("   • Count transactions");

    println!("\n🔹 Network Statistics:");
    println!("   • Network status");
    println!("   • Chain stats");
    println!("   • What's the network health?");
    println!("   • Recent blockhash");

    println!("\n🔹 Performance Analysis:");
    println!("   • What's the fastest block?");
    println!("   • Block production speed");

    println!("\n💡 Tips:");
    println!("   • Ask questions naturally - variations are understood!");
    println!("   • Include numbers to specify how many blocks to analyze");
    println!("   • Try combining keywords like 'biggest', 'last', 'recent', etc.");
    println!();
}

// 0xAbim: Print formatted block summary
// ++++++++++++++
fn print_block_summary(block: &BlockInfo) {
    let time = if let Some(t) = block.block_time {
        chrono::DateTime::from_timestamp(t, 0)
            .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_else(|| "Unknown".to_string())
    } else {
        "Unknown".to_string()
    };

    println!("  Slot {}: {} transactions | {}",
             block.slot,
             block.transaction_count,
             time);
}

// 0xAbim: Print formatted transaction summary
// ++++++++++++++
fn print_transaction_summary(tx: &TransactionInfo) {
    println!("   Signature: {}", truncate_signature(&tx.signature));
    println!("   Slot: {}", tx.slot);
    println!("   Fee: {} lamports ({:.6} SOL)", tx.fee, tx.fee as f64 / 1_000_000_000.0);
    println!("   Status: {}", if tx.is_success { "✅ Success" } else { "❌ Failed" });
    if !tx.accounts.is_empty() {
        println!("   Accounts: {}", tx.accounts.len());
        println!("     - {}", truncate_address(&tx.accounts[0]));
        if tx.accounts.len() > 1 {
            println!("     - {}", truncate_address(&tx.accounts[1]));
        }
    }
}

// 0xAbim: Truncate long addresses for display
// ++++++++++++++
fn truncate_address(addr: &str) -> String {
    if addr.len() > 12 {
        format!("{}...{}", &addr[..6], &addr[addr.len()-4..])
    } else {
        addr.to_string()
    }
}

// 0xAbim: Truncate long signatures for display
// ++++++++++++++
fn truncate_signature(sig: &str) -> String {
    if sig.len() > 16 {
        format!("{}...{}", &sig[..8], &sig[sig.len()-8..])
    } else {
        sig.to_string()
    }
}
