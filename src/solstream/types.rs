// 0xAbim: Type definitions for SolStream data structures
// +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++

use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;

// 0xAbim: Block information with essential metadata
// ++++++++++++++
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockInfo {
    pub slot: u64,
    pub blockhash: String,
    pub parent_slot: u64,
    pub block_time: Option<i64>,
    pub block_height: Option<u64>,
    pub transaction_count: usize,
}

// 0xAbim: Transaction summary for quick analysis
// ++++++++++++++
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionInfo {
    pub signature: String,
    pub slot: u64,
    pub block_time: Option<i64>,
    pub fee: u64,
    pub is_success: bool,
    pub accounts: Vec<String>,
    pub amount_transferred: Option<u64>, // For SOL transfers
}

// 0xAbim: Leader information for current slot
// ++++++++++++++
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderInfo {
    pub slot: u64,
    pub leader: String,
    pub next_leader: Option<String>,
}

// 0xAbim: Stream configuration options
// ++++++++++++++
#[derive(Debug, Clone)]
pub struct StreamConfig {
    pub rpc_url: String,
    pub ws_url: Option<String>,
    pub poll_interval_ms: u64,
    pub cache_size: usize,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            rpc_url: "https://api.mainnet-beta.solana.com".to_string(),
            ws_url: Some("wss://api.mainnet-beta.solana.com".to_string()),
            poll_interval_ms: 400, // 0xAbim: Match Solana's ~400ms slot time
            cache_size: 100,
        }
    }
}

// 0xAbim: Query filters for transaction searches
// ++++++++++++++
#[derive(Debug, Clone)]
pub struct TxFilter {
    pub min_amount: Option<u64>,
    pub max_amount: Option<u64>,
    pub accounts: Vec<Pubkey>,
    pub exclude_failed: bool,
}

impl Default for TxFilter {
    fn default() -> Self {
        Self {
            min_amount: None,
            max_amount: None,
            accounts: Vec::new(),
            exclude_failed: true,
        }
    }
}
