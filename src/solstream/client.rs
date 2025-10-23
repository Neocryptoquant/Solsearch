// 0xAbim: Main SolStream client for real-time blockchain data access
// +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++

use anyhow::{Context, Result};
use log::{debug, info, warn};
use solana_client::rpc_client::RpcClient;
use solana_client::rpc_config::RpcBlockConfig;
use solana_commitment_config::CommitmentConfig;
use solana_transaction_status::{TransactionDetails, UiTransactionEncoding};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::{interval, sleep};

use super::cache::StreamCache;
use super::types::*;

// 0xAbim: Main streaming client for blockchain data
// ++++++++++++++
pub struct SolStream {
    rpc: Arc<RpcClient>,
    config: StreamConfig,
    cache: Arc<StreamCache>,
}

impl SolStream {
    // 0xAbim: Create new SolStream with default mainnet config
    // ++++++++++++++
    pub fn new() -> Self {
        Self::with_config(StreamConfig::default())
    }

    // 0xAbim: Create SolStream with custom configuration
    // ++++++++++++++
    pub fn with_config(config: StreamConfig) -> Self {
        let rpc = Arc::new(RpcClient::new(config.rpc_url.clone()));
        let cache = Arc::new(StreamCache::new());

        info!("🌈 SolStream initialized with RPC: {}", config.rpc_url);

        Self { rpc, config, cache }
    }

    // 0xAbim: Test connection to RPC endpoint
    // ++++++++++++++
    pub fn test_connection(&self) -> Result<()> {
        self.rpc
            .get_health()
            .context("Failed to connect to RPC endpoint")?;
        info!("✅ Successfully connected to Solana RPC");
        Ok(())
    }

    // 0xAbim: Get current slot with caching
    // ++++++++++++++
    pub fn get_current_slot(&self) -> Result<u64> {
        self.rpc
            .get_slot_with_commitment(CommitmentConfig::confirmed())
            .context("Failed to get current slot")
    }

    // 0xAbim: Get detailed block information
    // ++++++++++++++
    pub async fn get_block_info(&self, slot: u64) -> Result<BlockInfo> {
        // 0xAbim: Check cache first
        // ++++++++++++++
        if let Some(cached) = self.cache.get_block(slot) {
            debug!("📦 Cache hit for slot {}", slot);
            return Ok(cached);
        }

        debug!("🔍 Fetching block {} from RPC", slot);

        // 0xAbim: Configure block request for minimal data
        // ++++++++++++++
        let config = RpcBlockConfig {
            encoding: Some(UiTransactionEncoding::Json),
            transaction_details: Some(TransactionDetails::Signatures),
            rewards: Some(false),
            commitment: Some(CommitmentConfig::confirmed()),
            max_supported_transaction_version: Some(0),
        };

        // 0xAbim: Fetch block from RPC
        // ++++++++++++++
        let block = self
            .rpc
            .get_block_with_config(slot, config)
            .context(format!("Failed to fetch block {}", slot))?;

        // 0xAbim: Extract block info
        // ++++++++++++++
        let block_info = BlockInfo {
            slot,
            blockhash: block.blockhash,
            parent_slot: block.parent_slot,
            block_time: block.block_time,
            block_height: block.block_height,
            transaction_count: block.transactions.as_ref().map(|t| t.len()).unwrap_or(0),
        };

        // 0xAbim: Cache for future use
        // ++++++++++++++
        self.cache.cache_block(slot, block_info.clone());

        Ok(block_info)
    }

    // 0xAbim: Get recent blockhash info
    // ++++++++++++++
    pub fn get_recent_blockhash(&self) -> Result<(String, u64)> {
        let (blockhash, last_valid_height) = self
            .rpc
            .get_latest_blockhash_with_commitment(CommitmentConfig::confirmed())
            .context("Failed to get recent blockhash")?;

        Ok((blockhash.to_string(), last_valid_height))
    }

    // 0xAbim: Get current leader for a slot
    // ++++++++++++++
    pub fn get_slot_leader(&self, slot: u64) -> Result<String> {
        // 0xAbim: Check cache first
        // ++++++++++++++
        if let Some(cached) = self.cache.get_leader(slot) {
            debug!("👑 Cache hit for leader at slot {}", slot);
            return Ok(cached);
        }

        debug!("🔍 Fetching leader for slot {} from RPC", slot);

        // 0xAbim: get_slot_leaders requires start_slot and limit
        // ++++++++++++++
        let leaders = self
            .rpc
            .get_slot_leaders(slot, 1)
            .context("Failed to get slot leader")?;

        let leader = leaders
            .first()
            .context("No leader found for slot")?
            .to_string();

        // 0xAbim: Cache the leader info
        // ++++++++++++++
        self.cache.cache_leader(slot, leader.clone());

        Ok(leader)
    }

    // 0xAbim: Get leader information with next leader prediction
    // ++++++++++++++
    pub async fn get_leader_info(&self) -> Result<LeaderInfo> {
        let slot = self.get_current_slot()?;
        let leader = self.get_slot_leader(slot)?;

        // 0xAbim: Try to get next leader (slot + 1)
        // ++++++++++++++
        let next_leader = self.get_slot_leader(slot + 1).ok();

        Ok(LeaderInfo {
            slot,
            leader,
            next_leader,
        })
    }

    // 0xAbim: Stream blocks in real-time
    // ++++++++++++++
    pub async fn stream_blocks<F>(&self, mut callback: F) -> Result<()>
    where
        F: FnMut(BlockInfo) + Send,
    {
        let mut last_slot = self.get_current_slot()?;
        let mut poll_timer = interval(Duration::from_millis(self.config.poll_interval_ms));

        info!("📡 Starting block stream from slot {}", last_slot);

        loop {
            poll_timer.tick().await;

            // 0xAbim: Check for new slot
            // ++++++++++++++
            match self.get_current_slot() {
                Ok(current_slot) => {
                    if current_slot > last_slot {
                        // 0xAbim: Process all missed slots
                        // ++++++++++++++
                        for slot in (last_slot + 1)..=current_slot {
                            match self.get_block_info(slot).await {
                                Ok(block_info) => {
                                    callback(block_info);
                                }
                                Err(e) => {
                                    warn!("⚠️  Failed to fetch block {}: {}", slot, e);
                                    // 0xAbim: Slot might be skipped, continue
                                    // ++++++++++++++
                                    continue;
                                }
                            }
                        }
                        last_slot = current_slot;
                    }
                }
                Err(e) => {
                    warn!("⚠️  Failed to get current slot: {}", e);
                    // 0xAbim: Retry after delay
                    // ++++++++++++++
                    sleep(Duration::from_secs(1)).await;
                }
            }
        }
    }

    // 0xAbim: Get multiple recent blocks (for queries like "last N blocks")
    // ++++++++++++++
    pub async fn get_recent_blocks(&self, count: u64) -> Result<Vec<BlockInfo>> {
        let current_slot = self.get_current_slot()?;
        let start_slot = current_slot.saturating_sub(count);

        info!("📦 Fetching {} recent blocks from slot {}", count, start_slot);

        let mut blocks = Vec::new();

        // 0xAbim: Fetch blocks concurrently for better performance
        // ++++++++++++++
        for slot in start_slot..=current_slot {
            match self.get_block_info(slot).await {
                Ok(block) => blocks.push(block),
                Err(e) => {
                    debug!("Skipped slot {}: {}", slot, e);
                    // 0xAbim: Some slots may be skipped by validators
                    // ++++++++++++++
                    continue;
                }
            }
        }

        Ok(blocks)
    }

    // 0xAbim: Get detailed transactions from a block
    // ++++++++++++++
    pub async fn get_block_transactions(&self, slot: u64) -> Result<Vec<TransactionInfo>> {
        let config = RpcBlockConfig {
            encoding: Some(UiTransactionEncoding::JsonParsed),
            transaction_details: Some(TransactionDetails::Full),
            rewards: Some(false),
            commitment: Some(CommitmentConfig::confirmed()),
            max_supported_transaction_version: Some(0),
        };

        let block = self
            .rpc
            .get_block_with_config(slot, config)
            .context(format!("Failed to fetch block {} transactions", slot))?;

        let mut transactions = Vec::new();

        // 0xAbim: Process each transaction in the block
        // ++++++++++++++
        if let Some(block_txs) = block.transactions {
            for encoded_tx in block_txs {
                if let Some(meta) = encoded_tx.meta {
                    if let solana_transaction_status::EncodedTransaction::Json(ui_tx) =
                        encoded_tx.transaction
                    {
                        let signature = ui_tx
                            .signatures
                            .first()
                            .map(|s| s.to_string())
                            .unwrap_or_default();

                        // 0xAbim: Extract account keys for analysis
                        // ++++++++++++++
                        let accounts = match &ui_tx.message {
                            solana_transaction_status::UiMessage::Parsed(parsed) => parsed
                                .account_keys
                                .iter()
                                .map(|pk| pk.pubkey.clone())
                                .collect(),
                            solana_transaction_status::UiMessage::Raw(raw) => {
                                raw.account_keys.clone()
                            }
                        };

                        transactions.push(TransactionInfo {
                            signature,
                            slot,
                            block_time: block.block_time,
                            fee: meta.fee,
                            is_success: meta.err.is_none(),
                            accounts,
                            amount_transferred: None, // 0xAbim: Will parse from instructions later
                        });
                    }
                }
            }
        }

        Ok(transactions)
    }
}

impl Default for SolStream {
    fn default() -> Self {
        Self::new()
    }
}
