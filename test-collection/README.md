# Sugar CLI Test Collection

This folder contains test assets and configuration for testing the Sugar CLI with custom Candy Machine and Candy Guard program IDs.

## Prerequisites

1. **Solana CLI configured** with your RPC and keypair:
   ```bash
   solana config set --url https://rpc.trashscan.io --keypair /path/to/your/keypair.json
   ```

2. **Sugar CLI built** from the parent directory:
   ```bash
   cd ..
   cargo build --release
   ```

## Custom Program IDs

This Sugar CLI fork is configured to use custom program IDs (defined in `src/program_ids.rs`):

| Program | Address |
|---------|---------|
| Candy Machine Core | `C4uXQZUKbtAqw6CxbQPG5vYYtpfmdQbWifam7DHX8xHz` |
| Candy Guard | `4v2v6Vt7vBZEa5JH2rYghZBziT2KY6hvxmQYUC8jhhHa` |
| Token Metadata | `metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s` (unchanged) |

## Usage

### 1. Validate Assets

Validate your NFT metadata files:

```bash
../target/release/sugar validate
```

### 2. Deploy Candy Machine

Deploy a candy machine with hidden settings (no external upload needed):

```bash
../target/release/sugar deploy \
  --keypair /path/to/your/keypair.json \
  --rpc-url https://rpc.trashscan.io \
  --config config.json \
  --cache cache.json
```

### 3. Add Guard (Optional)

Add a candy guard to your candy machine:

```bash
../target/release/sugar guard add \
  --keypair /path/to/your/keypair.json \
  --rpc-url https://rpc.trashscan.io \
  --config config.json \
  --cache cache.json
```

### 4. Mint NFT

Mint an NFT from your candy machine:

```bash
../target/release/sugar mint \
  --keypair /path/to/your/keypair.json \
  --rpc-url https://rpc.trashscan.io \
  --cache cache.json
```

### 5. Show Candy Machine Info

View your candy machine details:

```bash
../target/release/sugar show \
  --keypair /path/to/your/keypair.json \
  --rpc-url https://rpc.trashscan.io \
  --cache cache.json
```

## Files

- `config.json` - Candy machine configuration
- `cache.json` - Cache file with deployed addresses
- `assets/` - NFT metadata and images
  - `0.json`, `0.png` - NFT #0
  - `1.json`, `1.png` - NFT #1
  - `2.json`, `2.png` - NFT #2
  - `collection.json`, `collection.png` - Collection NFT

## Configuration Options

The `config.json` supports these key fields:

```json
{
  "tokenStandard": "nft",        // "nft" or "pnft"
  "number": 3,                    // Total NFTs
  "symbol": "TEST",               // Token symbol
  "sellerFeeBasisPoints": 500,    // Royalty (500 = 5%)
  "isMutable": true,              // Allow metadata updates
  "isSequential": false,          // Random or sequential minting
  "creators": [...],              // Creator addresses and shares
  "uploadMethod": "bundlr",       // Upload method (bundlr, aws, pinata, sdrive)
  "hiddenSettings": {...},        // For reveal mechanics (optional)
  "guards": {...}                 // Candy Guard settings (optional)
}
```

## Important Note

⚠️ **Program ID Mismatch**: If you see `DeclaredProgramIdMismatch` error, it means the deployed Candy Machine/Guard programs still have original Metaplex IDs hardcoded. You need to recompile those programs with your custom IDs.
