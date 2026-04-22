// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

//! Tauri invoke handlers for the mobile example wallet.
//!
//! Every command returns `Result<T, String>` so failures surface as
//! rejectable promises on the JS side.  Long-running work emits events
//! instead (see `sync-progress` and `wallet-state-changed`).

use std::path::PathBuf;

use curve25519_dalek::Scalar;
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use zeroize::Zeroizing;

use shekyl_crypto_pq::kem::{HybridX25519MlKem, KeyEncapsulation};
use shekyl_rpc::{FeePriority, Rpc};

use crate::daemon_rpc;
use crate::state::{AppState, Network, WalletPhase};
use crate::storage::{self, SecretBundle};
use crate::wallet::{Wallet, WalletError};

// ─────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────

fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map_err(|e| format!("could not resolve app data dir: {e}"))
}

fn decode_hex_32(s: &str, field: &'static str) -> Result<[u8; 32], String> {
    let v = hex::decode(s).map_err(|e| format!("{field}: {e}"))?;
    v.try_into()
        .map_err(|v: Vec<u8>| format!("{field}: expected 32 bytes, got {}", v.len()))
}

fn decode_hex_vec(s: &str, field: &'static str) -> Result<Vec<u8>, String> {
    hex::decode(s).map_err(|e| format!("{field}: {e}"))
}

fn network_code(n: Network) -> u8 {
    match n {
        Network::Mainnet => 0,
        Network::Testnet => 1,
        Network::Stagenet => 2,
    }
}

fn network_from_code(c: u8) -> Network {
    match c {
        1 => Network::Testnet,
        2 => Network::Stagenet,
        _ => Network::Mainnet,
    }
}

// ─────────────────────────────────────────────────────────────────────
// Serialized return types
// ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct WalletStatus {
    pub phase: WalletPhase,
    pub network: Option<Network>,
    pub height: u64,
    pub daemon_connected: bool,
}

#[derive(Debug, Serialize)]
pub struct BalanceView {
    pub total: u64,
    pub unlocked: u64,
    pub staked: u64,
    pub locked: u64,
}

#[derive(Debug, Serialize)]
pub struct TxRecord {
    pub tx_hash: String,
    pub direction: String,
    pub amount: u64,
    pub height: Option<u64>,
    pub timestamp: Option<u64>,
    pub confirmations: u64,
}

#[derive(Debug, Serialize)]
pub struct DaemonStatusView {
    pub connected: bool,
    pub url: String,
    pub network: Network,
    pub height: u64,
    pub target_height: u64,
}

#[derive(Debug, Serialize)]
pub struct SyncProgressView {
    pub height: u64,
    pub daemon_height: u64,
    pub outputs_found: u32,
    pub spends_detected: u32,
}

// ─────────────────────────────────────────────────────────────────────
// Daemon
// ─────────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn set_daemon_url(
    state: State<'_, AppState>,
    url: String,
    network: Network,
) -> Result<(), String> {
    *state.daemon_url.write().await = url;
    *state.network.write().await = network;
    Ok(())
}

#[tauri::command]
pub async fn get_daemon_status(
    state: State<'_, AppState>,
) -> Result<DaemonStatusView, String> {
    let url = state.daemon_url.read().await.clone();
    let net = *state.network.read().await;

    let rpc = match daemon_rpc::connect(&url).await {
        Ok(r) => r,
        Err(_) => {
            return Ok(DaemonStatusView {
                connected: false,
                url,
                network: net,
                height: 0,
                target_height: 0,
            });
        }
    };

    match daemon_rpc::snapshot(&rpc, &url).await {
        Ok(s) => Ok(DaemonStatusView {
            connected: s.connected,
            url: s.url,
            network: s.network,
            height: s.height,
            target_height: s.target_height,
        }),
        Err(_) => Ok(DaemonStatusView {
            connected: false,
            url,
            network: net,
            height: 0,
            target_height: 0,
        }),
    }
}

// ─────────────────────────────────────────────────────────────────────
// Wallet lifecycle
// ─────────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn create_wallet_random(
    app: AppHandle,
    state: State<'_, AppState>,
    network: Network,
    pin: String,
) -> Result<(), String> {
    // 1) Generate view + spend scalars.
    let mut spend_sec = Zeroizing::new([0u8; 32]);
    let mut view_sec = Zeroizing::new([0u8; 32]);
    OsRng.fill_bytes(spend_sec.as_mut());
    OsRng.fill_bytes(view_sec.as_mut());
    // Clamp to canonical by going through mod-order.
    let spend_scalar = Scalar::from_bytes_mod_order(*spend_sec);
    let view_scalar = Scalar::from_bytes_mod_order(*view_sec);
    *spend_sec = spend_scalar.to_bytes();
    *view_sec = view_scalar.to_bytes();

    // 2) Generate hybrid KEM keypair (public encap key is part of the address).
    let kem = HybridX25519MlKem;
    let (kem_pk, kem_sk) = kem
        .keypair_generate()
        .map_err(|e| format!("KEM keygen: {e}"))?;

    // 3) PQC (ML-DSA-65) signing secret — FOLLOWUP: derive deterministically from
    //    a master seed once the ML-DSA key rotation policy is finalized.  For
    //    the example wallet we store an empty placeholder; transactions
    //    requiring PQC-auth will refuse to build (see `Wallet::transfer`).
    let pqc_sk: Vec<u8> = Vec::new();

    let bundle = SecretBundle {
        view_sec: *view_sec,
        spend_sec: *spend_sec,
        x25519_sk: kem_sk.x25519,
        ml_kem_dk: kem_sk.ml_kem.clone(),
        ml_kem_ek: kem_pk.ml_kem,
        pqc_sk,
        network: network_code(network),
        primary_height: 0,
    };

    let dir = data_dir(&app)?;
    let kek = storage::derive_kek(&pin);
    storage::save_secrets(&dir, &kek, &bundle).map_err(|e| e.to_string())?;

    let mut w = Wallet::from_bundle(dir, bundle).map_err(|e| e.to_string())?;
    let daemon_url = state.daemon_url.read().await.clone();
    w.start_sync(app.clone(), daemon_url)
        .await
        .map_err(|e| e.to_string())?;
    *state.wallet.write().await = Some(w);
    *state.network.write().await = network;
    let _ = app.emit("wallet-state-changed", ());
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct HexKeyImport {
    pub view_sec: String,
    pub spend_sec: String,
    pub x25519_sk: String,
    pub ml_kem_dk: String,
    pub ml_kem_ek: String,
    pub pqc_sk: String,
    pub network: Network,
    pub pin: String,
}

#[tauri::command]
pub async fn import_wallet_from_hex_keys(
    app: AppHandle,
    state: State<'_, AppState>,
    args: HexKeyImport,
) -> Result<(), String> {
    let bundle = SecretBundle {
        view_sec: decode_hex_32(&args.view_sec, "view_sec")?,
        spend_sec: decode_hex_32(&args.spend_sec, "spend_sec")?,
        x25519_sk: decode_hex_32(&args.x25519_sk, "x25519_sk")?,
        ml_kem_dk: decode_hex_vec(&args.ml_kem_dk, "ml_kem_dk")?,
        ml_kem_ek: decode_hex_vec(&args.ml_kem_ek, "ml_kem_ek")?,
        pqc_sk: decode_hex_vec(&args.pqc_sk, "pqc_sk")?,
        network: network_code(args.network),
        primary_height: 0,
    };

    let dir = data_dir(&app)?;
    let kek = storage::derive_kek(&args.pin);
    storage::save_secrets(&dir, &kek, &bundle).map_err(|e| e.to_string())?;

    let mut w = Wallet::from_bundle(dir, bundle).map_err(|e| e.to_string())?;
    let daemon_url = state.daemon_url.read().await.clone();
    w.start_sync(app.clone(), daemon_url)
        .await
        .map_err(|e| e.to_string())?;
    *state.wallet.write().await = Some(w);
    *state.network.write().await = args.network;
    let _ = app.emit("wallet-state-changed", ());
    Ok(())
}

#[tauri::command]
pub async fn unlock(
    app: AppHandle,
    state: State<'_, AppState>,
    pin: String,
) -> Result<(), String> {
    let dir = data_dir(&app)?;
    let kek = storage::derive_kek(&pin);
    let bundle = storage::load_secrets(&dir, &kek).map_err(|e| e.to_string())?;
    let net = network_from_code(bundle.network);

    let mut w = Wallet::from_bundle(dir, bundle).map_err(|e| e.to_string())?;
    let daemon_url = state.daemon_url.read().await.clone();
    w.start_sync(app.clone(), daemon_url)
        .await
        .map_err(|e| e.to_string())?;

    *state.wallet.write().await = Some(w);
    *state.network.write().await = net;
    let _ = app.emit("wallet-state-changed", ());
    Ok(())
}

#[tauri::command]
pub async fn lock(state: State<'_, AppState>, app: AppHandle) -> Result<(), String> {
    let mut guard = state.wallet.write().await;
    if let Some(mut w) = guard.take() {
        w.stop_sync().await;
        // `w` is dropped here, which zeroizes the bundle and scanner.
        drop(w);
    }
    let _ = app.emit("wallet-state-changed", ());
    Ok(())
}

#[tauri::command]
pub async fn close_wallet(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    {
        let mut guard = state.wallet.write().await;
        if let Some(mut w) = guard.take() {
            w.stop_sync().await;
            drop(w);
        }
    }
    // Delete keyfile so next boot returns to Welcome.
    let dir = data_dir(&app)?;
    let kf = dir.join("keys.dat");
    if kf.exists() {
        std::fs::remove_file(&kf).map_err(|e| format!("remove keyfile: {e}"))?;
    }
    let _ = app.emit("wallet-state-changed", ());
    Ok(())
}

// ─────────────────────────────────────────────────────────────────────
// Reads
// ─────────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn get_wallet_status(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WalletStatus, String> {
    let guard = state.wallet.read().await;
    if let Some(w) = guard.as_ref() {
        let height = w.current_height().await;
        return Ok(WalletStatus {
            phase: WalletPhase::Ready,
            network: Some(w.network()),
            height,
            daemon_connected: false,
        });
    }
    drop(guard);
    let dir = data_dir(&app)?;
    let phase = if storage::keyfile_exists(&dir) {
        WalletPhase::Unlock
    } else {
        WalletPhase::NoWallet
    };
    Ok(WalletStatus {
        phase,
        network: None,
        height: 0,
        daemon_connected: false,
    })
}

#[tauri::command]
pub async fn get_address(
    state: State<'_, AppState>,
    #[allow(unused_variables)] account: Option<u32>,
    #[allow(unused_variables)] subaddress: Option<u32>,
) -> Result<String, String> {
    let guard = state.wallet.read().await;
    let w = guard.as_ref().ok_or_else(|| WalletError::NotOpen.to_string())?;
    // FOLLOWUP: honour subaddress indices once the example exposes multi-account UX.
    w.primary_address().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_balance(state: State<'_, AppState>) -> Result<BalanceView, String> {
    let guard = state.wallet.read().await;
    let w = guard.as_ref().ok_or_else(|| WalletError::NotOpen.to_string())?;
    let s = w.balance().await;
    Ok(BalanceView {
        total: s.total,
        unlocked: s.unlocked,
        staked: s.staked_total,
        locked: s.locked_by_timelock,
    })
}

#[tauri::command]
pub async fn get_transactions(
    state: State<'_, AppState>,
    #[allow(unused_variables)] offset: Option<u32>,
    #[allow(unused_variables)] limit: Option<u32>,
) -> Result<Vec<TxRecord>, String> {
    let _guard = state.wallet.read().await;
    // FOLLOWUP: stream transfers out of `WalletState` and join with block
    // timestamps from the cache.  The example currently renders "no history
    // yet" on the frontend; the balance card + sync progress are the v1 MVP.
    Ok(Vec::new())
}

#[tauri::command]
pub async fn get_sync_progress(
    state: State<'_, AppState>,
) -> Result<SyncProgressView, String> {
    let guard = state.wallet.read().await;
    let w = guard.as_ref().ok_or_else(|| WalletError::NotOpen.to_string())?;
    let height = w.current_height().await;
    Ok(SyncProgressView {
        height,
        daemon_height: 0,
        outputs_found: 0,
        spends_detected: 0,
    })
}

// ─────────────────────────────────────────────────────────────────────
// Writes
// ─────────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn estimate_fee(
    state: State<'_, AppState>,
    _priority: u8,
) -> Result<u64, String> {
    let url = state.daemon_url.read().await.clone();
    let rpc = daemon_rpc::connect(&url)
        .await
        .map_err(|e| format!("rpc: {e}"))?;
    let fee = rpc
        .get_fee_rate(FeePriority::Normal)
        .await
        .map_err(|e| format!("fee estimate: {e}"))?;
    // Rough per-tx estimate using the median weight of a 2-in 2-out transfer.
    // FOLLOWUP: pull the real weight from the signed transaction once
    // on-device-sign is productionized.
    const ESTIMATED_WEIGHT: usize = 2500;
    Ok(fee.calculate_fee_from_weight(ESTIMATED_WEIGHT))
}

#[tauri::command]
pub async fn transfer(
    state: State<'_, AppState>,
    destination: String,
    atomic_amount: u64,
    priority: u8,
) -> Result<String, String> {
    let mut guard = state.wallet.write().await;
    let w = guard.as_mut().ok_or_else(|| WalletError::NotOpen.to_string())?;
    let prio = match priority {
        0 => FeePriority::Unimportant,
        2 => FeePriority::Elevated,
        3 => FeePriority::Priority,
        _ => FeePriority::Normal,
    };
    w.transfer(&destination, atomic_amount, prio)
        .await
        .map_err(|e| e.to_string())
}
