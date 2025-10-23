# 🌈 Bifrost & SolSearch

**Bifrost**: A WebTransport proxy for sending Solana transactions directly to validator TPUs from browsers.

**SolSearch**: An AI-powered natural language search engine for the Solana blockchain.

Built by [@Ozodimgba](https://github.com/Ozodimgba)

## What's This?

This repository contains two powerful tools for Solana development:

### 🌉 Bifrost
A WebTransport-to-TPU proxy that lets browsers send transactions directly to Solana validators, bypassing traditional RPC infrastructure. Perfect for building high-performance web3 applications.

### 🔍 SolSearch
A ChatGPT-like interface for querying the Solana blockchain in real-time using natural language. Ask questions like "Who is the current leader?" or "What's the biggest transaction in the last 10 blocks?" and get instant, human-readable answers.

**SolSearch** is built on top of the Bifrost infrastructure, leveraging its efficient blockchain communication capabilities to provide real-time blockchain insights.

---

## 🚀 Quick Start: SolSearch

The fastest way to get started is with SolSearch - it works with mainnet out of the box!

### Try It Now (Mainnet)

```bash
# Interactive mode - like ChatGPT for Solana
cargo run --example solsearch_poc -- --interactive

# Single query mode
cargo run --example solsearch_poc -- --query "Who is the current leader?"
cargo run --example solsearch_poc -- --query "Show me the last 10 blocks"
cargo run --example solsearch_poc -- --query "What's the biggest transaction?"
cargo run --example solsearch_poc -- --query "network status"
```

### What Can You Ask?

SolSearch understands natural language! Try these:

**Leader & Validator Info:**
- "Who is the current leader?"
- "Current validator"
- "Who's leading now?"

**Block Queries:**
- "Show me the last 10 blocks"
- "Get recent blocks"
- "Block details for slot 375189908"

**Transaction Analysis:**
- "What's the biggest transaction in the last 10 blocks?"
- "How many transactions in the last 20 blocks?"
- "Find the most expensive tx"

**Network Statistics:**
- "Network status"
- "Chain stats"
- "What's the network health?"

**Performance Analysis:**
- "What's the fastest block?"
- "Block production speed"

### Interactive Mode

```bash
cargo run --example solsearch_poc -- --interactive

solsearch> Who is the current leader?
👑 Current Leader Information:
   Slot: 375189927
   Leader: HEL1US...e2TU
   Next Leader: 2GUnfx...1rSx

solsearch> network status
🌐 Solana Network Statistics:
   Current Slot: 375191658
   Block Height: 353356147
   ...
```

### Custom RPC Endpoint

```bash
cargo run --example solsearch_poc -- --rpc-url https://your-custom-rpc.com --interactive
```

---

## 🌉 Quick Start: Bifrost

For direct validator communication and transaction submission:

### 1. Generate Certificates

```bash
# Make a folder for certs
mkdir certs

# Generate a self-signed certificate (valid for 10 days)
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 \
  -days 10 -nodes -keyout certs/key.pem -out certs/cert.pem \
  -subj "/CN=localhost" \
  -addext "subjectAltName=DNS:localhost,IP:127.0.0.1"
```

Yeah, it's a long command. Just copy-paste it and you're good.

### 2. Start a Local Validator

Fire up a test validator in a separate terminal:
```bash
solana-test-validator
```

Let it run. You'll see some logs scroll by - that's normal.

### 3. Run Bifrost

In another terminal:
```bash
cargo run

or the way I prefer to run it

RUST_LOG=info cargo run
```

You should see:
```
[INFO] Starting Bifrost on [::]:4433
[INFO] Loaded 1 certificate(s) and private key
```

Cool, Bifrost is listening.

### 4. Test It

You've got two options:

**Option A: Run the Rust example**
```bash
cargo run --example client
```

**Option B: Test from your browser**

Just open `test.html` in your browser (Chrome/Edge work best).

Click "Test Connection" then "Send Transaction". You'll see the whole flow happen right in the browser console.

If everything works, you'll see:
```
Connecting to Bifrost at https://127.0.0.1:4433
Connected to Bifrost successfully
Generated keypair: ...
Requesting airdrop of 2 SOL
Airdrop confirmed!
...
Transaction sent successfully
```

Boom. Your transaction just went directly to the validator's TPU.

## What Just Happened?

1. The client connected to Bifrost over WebTransport (like WebSockets but faster)
2. Bifrost received your transaction
3. Bifrost forwarded it to the validator's TPU via QUIC
4. The validator processed it

No RPC in the middle. Just you → Bifrost → validator.

## Browser Support

WebTransport works in:
- Chrome/Edge 97+
- Firefox (behind a flag)
- Safari (not yet)

For Safari users, you'll need to use the Rust client for now, sorry.

## Troubleshooting

**"Airdrop timeout"**
- Make sure `solana-test-validator` is actually running
- Try restarting it with `solana-test-validator --reset`

**"Failed to establish QUIC connection"**
- Check that the validator is running (you should see logs)
- The validator's TPU port is usually 8009 for local testing

**"Certificate error"**
- Regenerate your certs with the command above
- Make sure they're in the `certs/` directory

## Using in Production

For mainnet, you'll need:
- Real TLS certificates (not self-signed)
- Leader schedule tracking (to send to the right validator)
- Proper error handling and retries

But for now, this gets you up and running locally.

---

## 📦 Examples & Tools Reference

This repository includes several example tools and utilities:

### SolSearch Tools

#### `solsearch_poc`
**Location**: `examples/solsearch_poc.rs`

The main SolSearch interface - an interactive CLI for querying Solana blockchain data using natural language.

**Features:**
- Natural language query parsing with fuzzy matching
- Interactive ChatGPT-like interface
- Single query mode for scripting
- Real-time mainnet data
- Comprehensive network statistics
- Transaction analysis and counting
- Block production speed metrics

**Usage:**
```bash
# Interactive mode
cargo run --example solsearch_poc -- --interactive

# Single query
cargo run --example solsearch_poc -- --query "network status"

# Custom RPC
cargo run --example solsearch_poc -- --rpc-url https://api.devnet.solana.com
```

**What it queries:**
- Current slot and block height
- Leader information and schedules
- Recent blocks with timestamps
- Transaction counts and statistics
- Network health and status
- Block production performance
- Transaction fee analysis

---

### Bifrost Transaction Tools

#### `client`
**Location**: `examples/client.rs`

Rust client example for sending transactions through Bifrost to a validator's TPU.

**What it does:**
- Connects to Bifrost via WebTransport
- Generates a keypair
- Requests airdrop (devnet/testnet)
- Creates and signs a transfer transaction
- Sends transaction directly to validator TPU
- Confirms transaction on-chain

**Usage:**
```bash
# Requires Bifrost server and local validator running
cargo run --example client
```

**Use case:** Testing direct TPU submission from Rust applications.

---

#### `interact`
**Location**: `examples/interact.rs`

Interactive RPC client for exploring recent blocks and transactions.

**What it does:**
- Fetches recent block with configurable slot offset
- Displays block metadata (slot, hash, parent, time, height)
- Lists all transaction signatures in the block
- Optional vote transaction filtering

**Usage:**
```bash
# Query recent block on localhost
cargo run --example interact

# Mainnet with custom RPC
cargo run --example interact -- --rpc-url https://api.mainnet-beta.solana.com

# Exclude vote transactions
cargo run --example interact -- --exclude-votes

# Query older block (5 slots back)
cargo run --example interact -- --offset 5
```

**Use case:** Manual blockchain exploration and transaction inspection.

---

#### `query_recent_block`
**Location**: `examples/query_recent_block.rs`

Focused tool for querying recent block information with detailed transaction listings.

**What it does:**
- Fetches recent blockhash info
- Retrieves block details at specific slot
- Parses transaction data (signatures, account keys, metadata)
- Filters vote transactions
- Displays transaction success/failure status

**Usage:**
```bash
# Query localhost validator
cargo run --example query_recent_block

# Query mainnet
cargo run --example query_recent_block -- --rpc-url https://api.mainnet-beta.solana.com

# Exclude vote transactions
cargo run --example query_recent_block -- --exclude-votes
```

**Use case:** Detailed block and transaction analysis.

---

#### `stream_blocks`
**Location**: `examples/stream_blocks.rs`

Real-time block streaming tool for monitoring new blocks as they're produced.

**What it does:**
- Continuously polls for new blocks
- Displays block metadata in real-time
- Shows recent blockhash and last valid height
- Reports block time and timestamps
- Tracks block production cadence

**Usage:**
```bash
# Stream mainnet blocks
cargo run --example stream_blocks

# Stream with custom RPC
cargo run --example stream_blocks -- --rpc-url https://api.devnet.solana.com
```

**Use case:** Real-time blockchain monitoring and analysis.

---

## 🏗️ Architecture

### SolStream Module

The `src/solstream/` module powers SolSearch with efficient blockchain data access:

**Components:**
- `client.rs` - Main streaming client with caching and RPC management
- `types.rs` - Data structures (BlockInfo, TransactionInfo, LeaderInfo)
- `cache.rs` - Multi-tier TTL-based caching for performance
- `mod.rs` - Module exports

**Features:**
- Smart caching (1s for blocks, 5s for leaders)
- Concurrent block fetching
- Real-time polling with configurable intervals
- Automatic retry and error handling
- Mainnet/devnet/testnet support

---

## 🎯 Use Cases

**SolSearch is perfect for:**
- Blockchain explorers and monitoring tools
- Developer debugging and analysis
- Network health monitoring
- Transaction pattern analysis
- Educational tools for learning Solana
- API alternatives for simple queries

**Bifrost is perfect for:**
- High-performance trading applications
- Browser-based wallets
- Direct validator interaction
- Reducing RPC dependency
- Low-latency transaction submission

---

## 🛠️ Development

### Project Structure

```
bifrost/
├── src/
│   ├── lib.rs              # Library exports
│   ├── main.rs             # Bifrost server binary
│   └── solstream/          # SolSearch streaming module
│       ├── mod.rs
│       ├── client.rs       # Main SolStream client
│       ├── types.rs        # Data structures
│       └── cache.rs        # Caching layer
├── examples/
│   ├── solsearch_poc.rs    # SolSearch interactive CLI
│   ├── client.rs           # Bifrost transaction client
│   ├── interact.rs         # Block explorer
│   ├── query_recent_block.rs
│   └── stream_blocks.rs    # Real-time block monitor
├── test.html               # Browser WebTransport test
└── ARCHITECTURE.md         # Detailed architecture docs
```

### Building

```bash
# Build everything
cargo build

# Build specific example
cargo build --example solsearch_poc

# Run tests
cargo test

# Build optimized release
cargo build --release
```

---

## 🚧 Roadmap

### SolSearch
- [ ] LLM integration for advanced query understanding
- [ ] WebSocket real-time updates
- [ ] Account balance and token queries
- [ ] Historical data analysis
- [ ] Web UI interface
- [ ] API server mode
- [ ] Geyser plugin integration for ultra-low latency

### Bifrost
- [ ] Leader schedule tracking for mainnet
- [ ] Production TLS certificate support
- [ ] Connection pooling and load balancing
- [ ] Transaction retry logic
- [ ] Metrics and monitoring

---

## 📜 License

AGPL-3.0

---

## 🙏 Credits

**Creator**: [@Ozodimgba](https://github.com/Ozodimgba)

SolSearch was born from the Bifrost infrastructure, evolving the idea of direct blockchain communication into an accessible, conversational interface for Solana data.

---

**Questions? Issues? PRs welcome. Keep it chill.** ✌️