# Demo Blockchain — UTXO Model in Rust

A blockchain implementation built from scratch in Rust, using the **UTXO (Unspent Transaction Output)** model — the same transaction model used by Bitcoin.

**Language:** Rust | **Consensus:** Aura + GRANDPA | **Encoding:** SCALE codec

---

## What is UTXO?

Instead of accounts with balances, UTXO works like physical cash — you own discrete coins. To send value, you spend existing coins and create new ones. Each coin can only be spent once.

Example:
- Alice starts with a UTXO worth **100**
- She spends it → Bob gets **50**, validators get the **50** tip
- Alice's original UTXO is destroyed

---

## Project Structure

```
Demo-BlockChain/
├── node/               # Binary crate — CLI, service, chain spec
│   └── src/
│       ├── main.rs         # Entry point
│       ├── command.rs      # CLI command handling
│       ├── chain_spec.rs   # Genesis configuration
│       └── service.rs      # Node service
├── runtime/            # Runtime crate — blockchain logic
│   └── src/
│       ├── lib.rs          # Runtime wiring
│       └── utxo.rs         # UTXO pallet (core logic)
├── scripts/
│   └── init.sh         # Wasm build environment setup
└── Cargo.toml          # Workspace manifest
```

---

## Installation

### 1. Install Rust

```bash
curl https://sh.rustup.rs -sSf | sh
rustup update nightly
rustup target add wasm32-unknown-unknown --toolchain nightly
rustup update stable
```

### 2. Clone & Build

```bash
git clone <your-repo-url>
cd Demo-BlockChain

./scripts/init.sh
cargo build --release
```

---

## Running

```bash
# Start a local dev chain
./target/release/utxo-workshop --dev

# Reset chain state
./target/release/utxo-workshop purge-chain --dev
```

---

## Tests

```bash
cargo test -p utxo-runtime
```

---

## UTXO Pallet (`runtime/src/utxo.rs`)

Core logic of the blockchain. Defines:

- **`TransactionInput`** — references a UTXO to spend, with a signature proving ownership
- **`TransactionOutput`** — a new UTXO with a value and owner public key
- **`Transaction`** — inputs to spend + outputs to create
- **`UTXOStore`** — on-chain storage of all unspent outputs
- **`spend`** — the extrinsic (callable function) to submit a transaction

### Security — transactions are validated against:
- Empty transactions
- Invalid signatures
- Double-spending the same input
- Outputs exceeding input value
- Integer overflow
- Duplicate outputs
- Zero-value outputs (sinking funds permanently)

---

## Connecting via Polkadot JS UI

1. Open [Polkadot JS Apps](https://polkadot.js.org/apps/#/settings)
2. **Settings > General** → select **Local Node**
3. **Settings > Developer** → paste custom types:

```json
{
  "Address": "AccountId",
  "LookupSource": "AccountId",
  "Value": "u128",
  "TransactionInput": {
    "outpoint": "Hash",
    "sigscript": "H512"
  },
  "TransactionOutput": {
    "value": "Value",
    "pubkey": "Hash"
  },
  "Transaction": {
    "inputs": "Vec<TransactionInput>",
    "outputs": "Vec<TransactionOutput>"
  }
}
```

---

## Tech Stack

| Component | Technology |
|---|---|
| Language | Rust |
| Block authoring | Aura |
| Finality | GRANDPA |
| Transaction model | UTXO |
| Encoding | SCALE codec |
