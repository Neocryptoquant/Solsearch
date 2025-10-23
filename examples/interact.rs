use anyhow::Context;
use clap::Parser;
use solana_client::rpc_client::RpcClient;
use solana_client::rpc_config::RpcBlockConfig;
use solana_transaction_status::{
    UiTransactionEncoding, TransactionDetails, UiTransaction
};
use solana_commitment_config::CommitmentConfig;
use serde_json::json;
use std::path::PathBuf;

const DEFAULT_RPC_URL: &str = "https://api.mainnet-beta.solana.com";
const LAMPORTS_PER_SOL: u64 = 1_000_000_000;
const VOTE_PROGRAM_ID: &str = "Vote111111111111111111111111111111111111111";

#[derive(Parser, Debug)]
#[command(version, about = "Query recent Solana block txs, Bifrost-style", long_about = None)]
struct Args {
    /// RPC URL (e.g., http://127.0.0.1:8899 for local)
    #[arg(short, long, default_value = DEFAULT_RPC_URL)]
    rpc_url: String,

    /// Number of txs to fetch (default 10)
    #[arg(short, long, default_value_t = 10)]
    limit: usize,

    /// Output format: markdown (default) or json
    #[arg(short, long, default_value = "markdown")]
    format: String,

    /// Output file (optional; JSON only)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Exclude vote transactions (default: true)
    #[arg(long, default_value_t = true)]
    exclude_votes: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    let args = Args::parse();
    println!("Connecting to RPC at {}", args.rpc_url);

    let rpc_client = connect_to_rpc(&args.rpc_url)?;
    let transactions = query_recent_block_transactions(&rpc_client, &args).await?;

    match args.format.as_str() {
        "markdown" => print_markdown_table(&transactions),
        "json" => {
            let output = json!({ "transactions": transactions });
            if let Some(path) = args.output {
                std::fs::write(&path, serde_json::to_string_pretty(&output)?)
                    .context("Failed to write output file")?;
                println!("Output written to {:?}", path);
            } else {
                println!("{}", serde_json::to_string_pretty(&output)?);
            }
        }
        _ => anyhow::bail!("Unsupported format: {}", args.format),
    }

    Ok(())
}

/// Connects to Solana RPC (Bifrost-inspired modularity).
fn connect_to_rpc(rpc_url: &str) -> anyhow::Result<RpcClient> {
    let client = RpcClient::new(rpc_url.to_string());
    // Optional: Ping with get_health for validation
    client.get_health()?;  // Errors if unhealthy
    Ok(client)
}

/// Queries the most recent block and returns up to N transactions (filtered).
async fn query_recent_block_transactions(
    rpc_client: &RpcClient,
    args: &Args,
) -> anyhow::Result<Vec<TransactionSummary>> {
    // Get latest slot
    let slot = rpc_client
        .get_slot_with_commitment(CommitmentConfig::confirmed())
        .context("Failed to get latest slot")?;

    println!("Fetching block at slot: {}", slot);

    // Config for parsed txs (json encoding for readability)
    let config = RpcBlockConfig {
        encoding: Some(UiTransactionEncoding::Json),
        transaction_details: Some(TransactionDetails::Full),
        rewards: Some(false),
        commitment: Some(CommitmentConfig::confirmed()),
        max_supported_transaction_version: Some(0),
    };

    // Fetch block
    let block = rpc_client
        .get_block_with_config(slot, config)
        .context("Failed to fetch block")?;

    let mut transactions = Vec::new();
    let block_txs = block
        .transactions
        .unwrap_or_default()
        .into_iter()
        .take(args.limit * 2);  // Oversample for filtering

    for encoded_tx in block_txs {
        let meta = encoded_tx
            .meta
            .context("Missing transaction metadata")?;

        // For Json encoding, use the transaction as UiTransaction directly
        let (signature, account_keys) = match &encoded_tx.transaction {
            solana_transaction_status::EncodedTransaction::Json(ui_tx) => {
                let sig = ui_tx
                    .signatures
                    .first()
                    .map(|s| s.to_string())
                    .unwrap_or_default();

                // Skip votes if flagged
                if args.exclude_votes && is_vote_transaction(ui_tx) {
                    continue;
                }

                let keys = extract_account_keys(&ui_tx.message);
                (sig, keys)
            }
            _ => continue, // Skip non-JSON encoded transactions
        };

        let fee = meta.fee;
        let is_success = meta.err.is_none();

        // Take first few accounts (payer + 2 others)
        let accounts: Vec<String> = account_keys
            .into_iter()
            .take(3)
            .collect();

        transactions.push(TransactionSummary {
            signature,
            fee,
            is_success,
            accounts,
            slot,
        });

        if transactions.len() >= args.limit {
            break;
        }
    }

    println!("Found {} non-vote transactions in block", transactions.len());
    Ok(transactions)
}

/// Extract account keys from UiMessage (handles both legacy and v0 messages)
fn extract_account_keys(message: &solana_transaction_status::UiMessage) -> Vec<String> {
    use solana_transaction_status::UiMessage;

    match message {
        UiMessage::Parsed(parsed) => {
            parsed.account_keys.iter()
                .map(|pk| pk.pubkey.clone())
                .collect()
        }
        UiMessage::Raw(raw) => {
            raw.account_keys.clone()
        }
    }
}

/// Checks if tx involves Vote program (simple heuristic).
fn is_vote_transaction(tx: &UiTransaction) -> bool {
    let account_keys = extract_account_keys(&tx.message);
    account_keys.iter().any(|key| key == VOTE_PROGRAM_ID)
}

/// Prints markdown table (human-readable).
fn print_markdown_table(transactions: &[TransactionSummary]) {
    println!("# Recent Block Transactions (Slot: {})\n", transactions.first().map(|t| t.slot).unwrap_or(0));
    println!("| Signature (short) | Fee (SOL) | Status | Key Accounts |");
    println!("|--------------------|-----------|--------|--------------|");
    for tx in transactions {
        let short_sig = if tx.signature.len() >= 8 {
            &tx.signature[..8]  // Truncate for table
        } else {
            &tx.signature
        };
        let accounts = tx.accounts.join(", ");
        println!(
            "| {}... | {:.6} | {} | {} |",
            short_sig,
            tx.fee as f64 / LAMPORTS_PER_SOL as f64,
            if tx.is_success { "Success" } else { "Failed" },
            accounts
        );
    }
}

/// Enhanced summary struct (JSON-serializable).
#[derive(serde::Serialize)]
struct TransactionSummary {
    signature: String,
    fee: u64,
    is_success: bool,
    accounts: Vec<String>,
    slot: u64,
}
