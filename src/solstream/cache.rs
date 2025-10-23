// 0xAbim: Caching layer for reducing RPC calls and improving performance
// +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++

use dashmap::DashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use super::types::BlockInfo;

// 0xAbim: Cache entry with TTL tracking
// ++++++++++++++
#[derive(Clone)]
struct CacheEntry<T> {
    data: T,
    inserted_at: Instant,
    ttl: Duration,
}

impl<T> CacheEntry<T> {
    fn new(data: T, ttl: Duration) -> Self {
        Self {
            data,
            inserted_at: Instant::now(),
            ttl,
        }
    }

    fn is_expired(&self) -> bool {
        self.inserted_at.elapsed() > self.ttl
    }
}

// 0xAbim: Multi-tier cache for different data types
// ++++++++++++++
pub struct StreamCache {
    // 0xAbim: Hot cache for current slot data (1s TTL)
    // ++++++++++++++
    blocks: Arc<DashMap<u64, CacheEntry<BlockInfo>>>,

    // 0xAbim: Leader schedule cache (5s TTL)
    // ++++++++++++++
    leaders: Arc<DashMap<u64, CacheEntry<String>>>,
}

impl StreamCache {
    pub fn new() -> Self {
        Self {
            blocks: Arc::new(DashMap::new()),
            leaders: Arc::new(DashMap::new()),
        }
    }

    // 0xAbim: Cache block info with 1 second TTL
    // ++++++++++++++
    pub fn cache_block(&self, slot: u64, block: BlockInfo) {
        let entry = CacheEntry::new(block, Duration::from_secs(1));
        self.blocks.insert(slot, entry);

        // 0xAbim: Clean up old entries
        // ++++++++++++++
        self.blocks.retain(|_, v| !v.is_expired());
    }

    // 0xAbim: Get cached block if still valid
    // ++++++++++++++
    pub fn get_block(&self, slot: u64) -> Option<BlockInfo> {
        self.blocks.get(&slot).and_then(|entry| {
            if entry.is_expired() {
                None
            } else {
                Some(entry.data.clone())
            }
        })
    }

    // 0xAbim: Cache leader info with 5 second TTL
    // ++++++++++++++
    pub fn cache_leader(&self, slot: u64, leader: String) {
        let entry = CacheEntry::new(leader, Duration::from_secs(5));
        self.leaders.insert(slot, entry);
        self.leaders.retain(|_, v| !v.is_expired());
    }

    // 0xAbim: Get cached leader if still valid
    // ++++++++++++++
    pub fn get_leader(&self, slot: u64) -> Option<String> {
        self.leaders.get(&slot).and_then(|entry| {
            if entry.is_expired() {
                None
            } else {
                Some(entry.data.clone())
            }
        })
    }

    // 0xAbim: Clear all cached data
    // ++++++++++++++
    pub fn clear(&self) {
        self.blocks.clear();
        self.leaders.clear();
    }
}

impl Default for StreamCache {
    fn default() -> Self {
        Self::new()
    }
}
