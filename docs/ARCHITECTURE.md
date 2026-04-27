# Architecture

## Dependency graph

```
┌──────────────────────────────────────────────────────────────────┐
│                    React 19 + Tailwind 4 (src/)                  │
│   Welcome · Restore · Unlock · Dashboard · Receive · Send ·      │
│                        Transactions · Settings                   │
└────────────────────────────┬─────────────────────────────────────┘
                             │ @tauri-apps/api  (invoke, events)
┌────────────────────────────▼─────────────────────────────────────┐
│                       Tauri 2 backend (Rust)                     │
│                                                                  │
│   commands.rs   ──▶   wallet.rs (Wallet)                         │
│                         │                                        │
│                         ├── ViewPair + Scanner     (shekyl-scanner)
│                         ├── WalletState            (shekyl-scanner)
│                         ├── sync::run_sync_loop    (flush_every_block=true)
│                         ├── SimpleRequestRpc       (shekyl-simple-request-rpc)
│                         ├── ShekylAddress          (shekyl-address)
│                         └── (feature on-device-sign: shekyl-tx-builder)
│                                                                  │
│   storage.rs  — XChaCha20-Poly1305 keyfile + rusqlite cache      │
│   daemon_rpc.rs — thin wrapper over shekyl-simple-request-rpc    │
└──────────────────────────────────────────────────────────────────┘
                             │
                             │ HTTP(S) rustls
                             ▼
                         shekyld (Shekyl daemon)
```

**Explicit non-dependencies** — these are what keeps the build
cross-compilable to Android NDK targets and iOS without changes:

- No `shekyl-ffi` (the C++ wallet2 bridge used by the desktop wallet).
- No `shekyl-engine-rpc` (another C++-linked crate).
- No `externalBin` or sidecar binaries in `tauri.conf.json`.

## Data flow: sync

1. User creates / imports / unlocks a wallet. `commands::unlock` decrypts
   `keys.dat` into a [`SecretBundle`](../src-tauri/src/storage.rs), builds a
   `ViewPair`, and hands it to `Wallet::from_bundle`.
2. `Wallet::start_sync` opens an RPC connection and spawns
   `shekyl_scanner::sync::run_sync_loop` with `flush_every_block = true` so
   the OS can kill the process at any time (mobile constraint).
3. For each block:
   - Scanner decapsulates PQC KEM ciphertexts with the stored
     `(x25519_sk, ml_kem_dk)` → recovers outputs + HKDF secrets.
   - `WalletState::process_scanned_outputs` inserts new transfers;
     `detect_spends` walks key images.
   - Progress is pushed to the frontend as `sync-progress` events.
   - Every block, the cache callback persists the latest height through
     `storage::set_cache_height`.
4. When the app locks / closes, the cancellation token flips and the task
   joins cleanly.

## Data flow: sign (v1)

`Wallet::transfer` returns `WalletError::Unsupported`. The UI surfaces this
as an amber banner on the Send page with a pointer to this document.

The v2 path (tracked below) would:

1. Select inputs from `WalletState::transfers()` using standard coin
   selection on unlocked, non-frozen, non-staked, non-timelocked transfers.
2. Fetch each input's precomputed curve-tree path from the daemon's FCMP
   path RPC route (JIT fetch, not cached — paths move with every block).
3. Construct destination `OutputInfo` records (HKDF-derived commitment
   mask, amount encryption).
4. Call `shekyl_tx_builder::sign_transaction` — this yields the BP+ range
   proof, the FCMP++ membership proof, and pseudo-out commitments.
5. Serialize the tx prefix, compute per-input PQC payload hashes, call
   `sign_pqc_auths` for Ed25519 + ML-DSA-65 auth blobs.
6. Broadcast via `/sendrawtransaction`.

## Security model

### Secrets boundary

Secrets never cross the Tauri command boundary:

- The JS layer sees addresses, balances, tx hashes, and sync events.
- Rust-side, every secret is wrapped in `Zeroizing` / `Zeroize` /
  `ZeroizeOnDrop` so memory is wiped on drop.
- The `Wallet` struct's `Drop` impl cancels the sync task, and
  `SecretBundle` itself is `ZeroizeOnDrop`.

### Keyfile

`keys.dat` is a versioned AEAD blob:

```
8 bytes  "SHEKWAL1"       magic
1 byte   0x01              version
24 bytes                    XChaCha20 nonce
N bytes                     XChaCha20-Poly1305 ciphertext of
                            JSON({view_sec, spend_sec,
                                  x25519_sk, ml_kem_dk, ml_kem_ek,
                                  pqc_sk, network, primary_height})
```

The KEK is currently `SHA-256("shekyl-mobile-kek-v1\0" || PIN)`. **This is
not a production-grade KDF** — a short PIN is brute-forceable against a
captured keyfile. See the non-goals below.

## Non-goals (v1) — tracked as FOLLOWUP

Each item has a `FOLLOWUP:` marker in the code where work begins.

- **On-device FCMP++ signing** — `Wallet::transfer` returns
  `Unsupported`. Paired-desktop-signer is the recommended path until a
  dedicated spike benchmarks the FCMP++ prover on ARMv8. Gate: cargo
  feature `on-device-sign` in `src-tauri/Cargo.toml`.
- **Mnemonic import/export** — seed-phrase derivation lives in C++
  `wallet2` today. The mobile wallet accepts the six hex components
  exported from desktop.
- **Android Keystore KEK** — `tauri-plugin-biometric` is loaded on
  `cfg(mobile)` but the KEK is still PIN-derived in `storage::derive_kek`.
  Swap in a Keystore-wrapped random KEK + biometric-gated unwrap.
- **Transaction history rendering** — `get_transactions` returns an empty
  vector; the UI shows "No transactions yet". The underlying data is
  available in `WalletState::transfers()`; serialisation + join with block
  timestamps is the v1.1 item.
- **Subaddress UX** — `get_address` ignores the `account` / `subaddress`
  arguments. The backend has `Scanner::register_subaddress` already.
- **iOS build** — works in theory, untested in v1.
- **Compact blocks / committed filters** — v1 streams full blocks from a
  Shekyl seed node. See the Mobile Wallet feasibility analysis canvas for
  the cost model.

## Directory map (quick reference)

| Path                              | Purpose                                        |
|-----------------------------------|------------------------------------------------|
| `src/App.tsx`                     | Router + `WalletGate` phase switch             |
| `src/context/WalletContext.tsx`   | `invoke` + event listeners, wallet state cache |
| `src/context/DaemonContext.tsx`   | Daemon status polling                          |
| `src/pages/`                      | 8 top-level screens                            |
| `src-tauri/src/lib.rs`            | Plugin wiring + invoke handler                 |
| `src-tauri/src/wallet.rs`         | Core wallet service                            |
| `src-tauri/src/storage.rs`        | Keyfile + SQLite cache                         |
| `src-tauri/src/commands.rs`       | Tauri `#[command]` glue                        |
| `src-tauri/tauri.conf.json`       | Bundle config (Android identifier, minSdk 26)  |
