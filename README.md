# 🔍 SolSearch

**Natural language search engine for the Solana blockchain**

Ask questions in plain English, get real-time blockchain data. Built by [@Ozodimgba](https://github.com/Ozodimgba)

## Quick Start

```bash
# Interactive mode
cargo run --example solsearch_poc -- --interactive

# Single query
cargo run --example solsearch_poc -- --query "Who is the current leader?"
```

### Example Queries

```
"Who is the current leader?"
"Show me the last 10 blocks"
"What's the biggest transaction?"
"Network status"
"How many transactions in the last 20 blocks?"
```

Works with mainnet, devnet, and testnet out of the box.

---

## Available Examples

- `solsearch_poc` - Interactive natural language blockchain queries
- `stream_blocks` - Real-time block monitoring
- `interact` - Block explorer with transaction details
- `query_recent_block` - Detailed block analysis
- `client` - Bifrost WebTransport transaction client

---

## Bifrost Setup

For direct validator TPU communication:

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

```bash
cargo run --example client
```

Or open `test.html` in Chrome/Edge for browser testing.

---

## License

AGPL-3.0 - Built by [@Ozodimgba](https://github.com/Ozodimgba)