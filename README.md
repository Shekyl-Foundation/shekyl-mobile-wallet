# Shekyl Mobile Wallet (example)

An intentionally small, Android-first [Tauri 2](https://v2.tauri.app/) wallet
built on Shekyl's **pure-Rust** scanning and RPC stack. It pairs the visual
language of [`shekyl-gui-wallet`](../shekyl-gui-wallet) with a mobile-friendly
shell (bottom nav, safe-area insets, touch-first inputs) so the same brand
palette ships on both form factors.

> **Status:** v1 reference / example. Testnet by default. On-device FCMP++
> signing is a non-goal for v1 — see
> [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md#non-goals).

## What works in v1

- View-only synchronization against a `shekyld` daemon over HTTP(S) via the
  pure-Rust `shekyl-simple-request-rpc` client (rustls) — no C++ linkage.
- Hybrid PQC output recovery (X25519 + ML-KEM-768) through `shekyl-scanner`.
- Balance + sync-progress surfaced live on Dashboard via Tauri events
  (`sync-progress`, `wallet-state-changed`).
- Address rendering (full 3-segment Bech32m + QR via `qrcode.react`).
- Encrypted on-disk keyfile (XChaCha20-Poly1305, PIN-derived KEK — see
  non-goals for the Keystore follow-up).
- SQLite wallet cache (`rusqlite` bundled) so sync resumes across restarts.

## What v1 deliberately doesn't do

- **Transaction signing.** The `transfer` command returns a typed
  `Unsupported` error on both desktop and mobile builds. The UI shows a
  clear banner explaining why and points users to a paired-desktop
  signer. See
  [docs/ARCHITECTURE.md §Non-goals](docs/ARCHITECTURE.md#non-goals).
- **Mnemonic / seed-phrase derivation.** The C++ `wallet2` mnemonic path
  is the source of truth today; wiring it into a pure-Rust mobile build
  is tracked as a separate item.
- **Android Keystore-backed KEK.** `tauri-plugin-biometric` is loaded on
  `cfg(mobile)` but the reference impl derives the KEK from the user's
  PIN — also in non-goals.

## Project layout

```
shekyl-mobile-wallet/
├─ src/                      # React 19 + Vite 8 + Tailwind 4 frontend
│  ├─ components/            # Layout, BottomNav, BalanceCard, …
│  ├─ context/               # WalletContext, DaemonContext
│  ├─ pages/                 # Welcome, Restore, Unlock, Dashboard,
│  │                          Receive, Send, Transactions, Settings
│  ├─ styles/globals.css     # Ported gold/purple/magenta @theme + mobile tweaks
│  └─ lib/format.ts          # SKL atomic-unit helpers
├─ src-tauri/                # Pure-Rust backend (no shekyl-ffi / C++)
│  ├─ src/
│  │  ├─ lib.rs              # Plugin registration + invoke_handler
│  │  ├─ state.rs            # AppState, Network
│  │  ├─ storage.rs          # AEAD keyfile + SQLite cache
│  │  ├─ daemon_rpc.rs       # Thin wrapper over shekyl-simple-request-rpc
│  │  ├─ wallet.rs           # Composed Scanner + WalletState + sync loop
│  │  └─ commands.rs         # Tauri invoke handlers
│  ├─ capabilities/default.json
│  └─ tauri.conf.json
└─ docs/ARCHITECTURE.md      # Dep graph, sync/sign data flow, non-goals
```

## Build & run

### Prerequisites

- Rust 1.80+ with stable toolchain.
- Node.js 20+ and npm.
- `shekyld` built from `shekyl-core` and running somewhere reachable.

### Desktop (dev loop)

```bash
cd shekyl-mobile-wallet
npm install
npm run tauri dev         # opens a desktop window for fast iteration
```

Desktop builds are supported only as a development convenience — mobile is
the shipping target.

### Android

Android builds require the Android SDK, NDK, and a JDK:

```bash
export ANDROID_HOME=/path/to/Android/Sdk
export NDK_HOME="$ANDROID_HOME/ndk/$(ls "$ANDROID_HOME/ndk" | head -n1)"
export JAVA_HOME=/path/to/jdk-17

rustup target add \
  aarch64-linux-android \
  x86_64-linux-android
```

Shekyl is 64-bit only. shekyl-core retired its 32-bit targets on security grounds in
`v3.1.0-alpha.5`: the post-quantum crates' constant-time guarantees assume native 64-bit
arithmetic, and `shekyl-crypto-pq`, which this wallet links, refuses to compile for a 32-bit
target. So the Android ABIs are `arm64-v8a` (devices) and `x86_64` (emulators), and `armv7` and
`x86` (i686) are not built.

Then initialise and build:

```bash
cd shekyl-mobile-wallet
npm install
npm run tauri android init           # one-time, generates src-tauri/gen/android/
npm run android:dev                  # live-reload on a connected device
npm run android:build                # emits debug APK
```

The generated Android project lives in `src-tauri/gen/android/` and is
git-ignored; re-running `android init` is safe.

### iOS

iOS builds are possible with `npm run tauri ios init` but are untested in
this v1 example. Apple-developer-account requirements apply. Track status
in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## First run

1. Point the app at a `shekyld` you control (Settings → Daemon), or use the
   defaults (`http://127.0.0.1:11029` for mainnet, `12029` testnet, `13029`
   stagenet). The Shekyl Foundation seed nodes run `restricted-rpc=1` and
   are appropriate for light/example use.
2. From the Welcome screen, either **Create new wallet** (generates fresh
   view/spend + PQC keys, stored encrypted on-device) or **Restore from hex
   keys** (paste the six hex components you can export from the desktop
   wallet).
3. Watch the Dashboard — the scanner starts in the background as soon as
   the wallet unlocks, and you'll see the "Syncing block N / M" progress
   row. Once synced, your balance appears.
4. Switch to Receive to show your address / QR. Switch to Send to try the
   signing path — it'll surface the "pair with a desktop wallet" message.

## Verify the build

The scripts run from the project root:

```bash
npm run typecheck                                    # TS
npm run build                                        # Vite production
cargo check --manifest-path src-tauri/Cargo.toml --no-default-features
```

## See also

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — dep graph, sync/sign data
  flow, and the explicit FOLLOWUP list.
- [`../shekyl-gui-wallet`](../shekyl-gui-wallet) — the desktop wallet whose
  visual language this project mirrors.
- [`../shekyl-core/rust/shekyl-scanner`](../shekyl-core/rust/shekyl-scanner)
  — the scanner crate powering sync.
