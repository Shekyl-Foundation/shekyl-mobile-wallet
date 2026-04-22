// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

//! Composed pure-Rust wallet service.
//!
//! This module owns the five moving pieces the mobile example depends on:
//!
//! 1. The decrypted [`SecretBundle`] (wiped on drop).
//! 2. A [`shekyl_scanner::ViewPair`] + [`shekyl_scanner::Scanner`].
//! 3. A shared [`shekyl_scanner::WalletState`] kept behind a `tokio::Mutex`.
//! 4. A background sync task driven by
//!    [`shekyl_scanner::sync::run_sync_loop`] with `flush_every_block=true`.
//! 5. A SQLite cache for durability across app restarts (height only in the
//!    v1 example; transfer persistence is a FOLLOWUP).
//!
//! Secrets never cross the Tauri command boundary — the frontend only
//! receives addresses, balances, tx hashes, and sync events.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use curve25519_dalek::{constants::ED25519_BASEPOINT_TABLE, EdwardsPoint, Scalar};
use tauri::{AppHandle, Emitter};
use tokio::sync::{Mutex, RwLock};
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};
use zeroize::Zeroizing;

use shekyl_rpc::FeePriority;
use shekyl_scanner::{
    balance::BalanceSummary,
    sync::{self, SyncProgress as ScannerSyncProgress},
    wallet_state::WalletState,
    Scanner, ViewPair,
};
use shekyl_simple_request_rpc::SimpleRequestRpc;

use crate::state::Network;
use crate::storage::{self, SecretBundle};

const POLL_INTERVAL: Duration = Duration::from_secs(5);

/// Errors returned to the Tauri command layer.  The `Display` impl is shown
/// in toasts on the frontend; keep messages short and user-actionable.
#[derive(Debug, thiserror::Error)]
pub enum WalletError {
    #[error("no wallet is open")]
    NotOpen,
    #[error("wallet is locked — unlock with PIN first")]
    Locked,
    #[error("daemon not configured")]
    NoDaemon,
    #[error("storage: {0}")]
    Storage(#[from] crate::storage::StorageError),
    #[error("rpc: {0}")]
    Rpc(String),
    #[error("crypto: {0}")]
    Crypto(String),
    #[error("address: {0}")]
    Address(String),
    #[error("not supported in this build: {0}")]
    Unsupported(&'static str),
    #[error("invalid input: {0}")]
    InvalidInput(String),
}

impl From<shekyl_rpc::RpcError> for WalletError {
    fn from(e: shekyl_rpc::RpcError) -> Self {
        WalletError::Rpc(e.to_string())
    }
}

impl serde::Serialize for WalletError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

/// Progress payload emitted as a Tauri `sync-progress` event.
#[derive(Clone, Debug, serde::Serialize)]
pub struct SyncProgressEvent {
    pub height: u64,
    pub daemon_height: u64,
    pub outputs_found: usize,
    pub spends_detected: usize,
}

impl From<ScannerSyncProgress> for SyncProgressEvent {
    fn from(p: ScannerSyncProgress) -> Self {
        Self {
            height: p.height,
            daemon_height: p.daemon_height,
            outputs_found: p.outputs_found,
            spends_detected: p.spends_detected,
        }
    }
}

/// An open, unlocked wallet.
pub struct Wallet {
    network: Network,
    bundle: SecretBundle,
    spend_public: EdwardsPoint,
    view_public: EdwardsPoint,
    state: Arc<Mutex<WalletState>>,
    scanner: Arc<Mutex<Scanner>>,
    data_dir: PathBuf,
    sync_task: Option<SyncTask>,
}

struct SyncTask {
    cancel: CancellationToken,
    handle: tokio::task::JoinHandle<()>,
}

impl Wallet {
    /// Open a wallet from a decrypted [`SecretBundle`].
    pub fn from_bundle(data_dir: PathBuf, bundle: SecretBundle) -> Result<Self, WalletError> {
        let view_scalar = Scalar::from_bytes_mod_order(bundle.view_sec);
        let spend_scalar = Scalar::from_bytes_mod_order(bundle.spend_sec);
        let view_public = &view_scalar * ED25519_BASEPOINT_TABLE;
        let spend_public = &spend_scalar * ED25519_BASEPOINT_TABLE;

        let pair = ViewPair::new(
            spend_public,
            Zeroizing::new(view_scalar),
            Zeroizing::new(bundle.x25519_sk),
            Zeroizing::new(bundle.ml_kem_dk.clone()),
        )
        .map_err(|e| WalletError::Crypto(format!("view pair: {e}")))?;

        let spend_secret = Zeroizing::new(bundle.spend_sec);
        let scanner = Scanner::new(pair, spend_secret);

        let network = match bundle.network {
            1 => Network::Testnet,
            2 => Network::Stagenet,
            _ => Network::Mainnet,
        };

        Ok(Self {
            network,
            bundle,
            spend_public,
            view_public,
            state: Arc::new(Mutex::new(WalletState::new())),
            scanner: Arc::new(Mutex::new(scanner)),
            data_dir,
            sync_task: None,
        })
    }

    pub fn network(&self) -> Network {
        self.network
    }

    /// Render the full three-segment Shekyl address for account 0 / subaddress 0.
    ///
    /// The mobile example returns the classical+PQC composite; callers
    /// downstream can crop to the classical-only form for compact display.
    pub fn primary_address(&self) -> Result<String, WalletError> {
        let addr = shekyl_address::ShekylAddress::new(
            self.network.into(),
            self.spend_public.compress().to_bytes(),
            self.view_public.compress().to_bytes(),
            self.bundle.ml_kem_ek.clone(),
        );
        addr.encode().map_err(|e| WalletError::Address(e.to_string()))
    }

    /// Short classical-segment-only address (~113 chars).
    pub fn classical_display_address(&self) -> Result<String, WalletError> {
        let addr = shekyl_address::ShekylAddress::new(
            self.network.into(),
            self.spend_public.compress().to_bytes(),
            self.view_public.compress().to_bytes(),
            self.bundle.ml_kem_ek.clone(),
        );
        addr.encode_classical_display()
            .map_err(|e| WalletError::Address(e.to_string()))
    }

    pub async fn current_height(&self) -> u64 {
        self.state.lock().await.height()
    }

    /// Compute a balance summary from the in-memory state.
    pub async fn balance(&self) -> BalanceSummary {
        let state = self.state.lock().await;
        let height = state.height();
        BalanceSummary::compute(state.transfers(), height)
    }

    /// Start the background sync task.  Idempotent — calling twice is a no-op.
    pub async fn start_sync(
        &mut self,
        app: AppHandle,
        daemon_url: String,
    ) -> Result<(), WalletError> {
        if self.sync_task.is_some() {
            return Ok(());
        }

        let rpc = SimpleRequestRpc::new(daemon_url).await?;
        let scanner = Arc::clone(&self.scanner);
        let state = Arc::clone(&self.state);
        let data_dir = self.data_dir.clone();
        let cancel = CancellationToken::new();
        let cancel_loop = cancel.clone();
        let app_for_progress = app.clone();

        let handle = tokio::spawn(async move {
            let res = sync::run_sync_loop(
                rpc,
                scanner,
                state,
                cancel_loop,
                POLL_INTERVAL,
                true,
                move |p| {
                    let payload = SyncProgressEvent::from(p);
                    if let Err(e) = app_for_progress.emit("sync-progress", payload) {
                        warn!(error = %e, "failed to emit sync-progress event");
                    }
                },
                move |state| {
                    if let Ok(conn) = storage::open_cache(&data_dir) {
                        let _ = storage::set_cache_height(&conn, state.height());
                    }
                },
            )
            .await;

            if let Err(e) = res {
                error!(error = %e, "sync loop terminated with error");
            } else {
                info!("sync loop terminated cleanly");
            }
        });

        self.sync_task = Some(SyncTask { cancel, handle });
        Ok(())
    }

    /// Stop the sync task and wait for it to finish.
    pub async fn stop_sync(&mut self) {
        if let Some(task) = self.sync_task.take() {
            task.cancel.cancel();
            let _ = task.handle.await;
        }
    }

    /// Sign and broadcast a transfer.
    ///
    /// **This is a non-goal of the v1 mobile example** — see
    /// `docs/ARCHITECTURE.md §Non-goals`.  On-device FCMP++ proving adds
    /// significant latency (ARMv8 NEON benchmarks pending) and a JIT curve-
    /// tree path fetch path that is worth a dedicated spike.  Until the
    /// `on-device-sign` feature is enabled and implemented, this returns
    /// [`WalletError::Unsupported`] so the UI can show a clear message.
    pub async fn transfer(
        &mut self,
        _dest: &str,
        _atomic_amount: u64,
        _priority: FeePriority,
    ) -> Result<String, WalletError> {
        #[cfg(feature = "on-device-sign")]
        {
            return Err(WalletError::Unsupported(
                "on-device FCMP++ signing is wired up but pending a paired-desktop-signer \
                 fallback path; see docs/ARCHITECTURE.md",
            ));
        }
        #[cfg(not(feature = "on-device-sign"))]
        {
            Err(WalletError::Unsupported(
                "this build was compiled without the on-device-sign feature; \
                 pair with a desktop wallet to sign",
            ))
        }
    }
}

impl Drop for Wallet {
    fn drop(&mut self) {
        // Cancel the sync task if it's still running (the JoinHandle will be
        // dropped; any secrets it holds references to will then wind down).
        if let Some(task) = self.sync_task.take() {
            task.cancel.cancel();
        }
    }
}

/// Top-level handle held by Tauri commands.  Wraps an [`Option<Wallet>`] so
/// locking, closing, and re-opening can all happen without restructuring
/// `AppState`.
pub type WalletHandle = RwLock<Option<Wallet>>;
