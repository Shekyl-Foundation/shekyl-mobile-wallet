// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

//! Tauri backend for the Shekyl mobile example wallet.
//!
//! Deliberately small. Composes pure-Rust crates from `shekyl-core`:
//!
//! - `shekyl-scanner` — block scanning + `run_sync_loop` (`flush_every_block=true`).
//! - `shekyl-simple-request-rpc` — HTTP(S) RPC transport with rustls.
//! - `shekyl-address` — Bech32m address encoding.
//! - `shekyl-tx-builder` (feature `on-device-sign`) — FCMP++ signing.
//!
//! Secrets live only in the Rust backend; the JS side sees addresses,
//! balances, and tx hashes — never key material.

mod commands;
mod daemon_rpc;
mod state;
mod storage;
mod wallet;

use tracing_subscriber::EnvFilter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,shekyl_mobile_wallet_lib=debug")),
        )
        .try_init();

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(state::AppState::new());

    #[cfg(any(target_os = "android", target_os = "ios"))]
    let builder = builder.plugin(tauri_plugin_biometric::init());

    builder
        .invoke_handler(tauri::generate_handler![
            // Daemon
            commands::set_daemon_url,
            commands::get_daemon_status,
            // Wallet lifecycle
            commands::create_wallet_random,
            commands::import_wallet_from_hex_keys,
            commands::unlock,
            commands::lock,
            commands::close_wallet,
            // Reads
            commands::get_address,
            commands::get_balance,
            commands::get_transactions,
            commands::get_sync_progress,
            commands::get_wallet_status,
            // Writes
            commands::estimate_fee,
            commands::transfer,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Shekyl Mobile");
}
