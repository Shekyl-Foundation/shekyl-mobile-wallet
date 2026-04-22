// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

//! Application-level state for the Tauri backend.
//!
//! Owns the single optional [`Wallet`] and the current daemon URL.  The
//! wallet handle is guarded by a `tokio::sync::RwLock` so commands can
//! acquire it without blocking the Tauri command dispatcher.

use std::sync::Arc;

use tokio::sync::RwLock;

use crate::wallet::Wallet;

/// Serializable wallet phase exposed to the frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WalletPhase {
    Loading,
    NoWallet,
    Unlock,
    Ready,
}

/// Mobile-only networks are the same three used by the desktop wallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    Mainnet,
    Testnet,
    Stagenet,
}

impl From<Network> for shekyl_address::Network {
    fn from(n: Network) -> Self {
        match n {
            Network::Mainnet => shekyl_address::Network::Mainnet,
            Network::Testnet => shekyl_address::Network::Testnet,
            Network::Stagenet => shekyl_address::Network::Stagenet,
        }
    }
}

impl From<shekyl_address::Network> for Network {
    fn from(n: shekyl_address::Network) -> Self {
        match n {
            shekyl_address::Network::Mainnet => Network::Mainnet,
            shekyl_address::Network::Testnet => Network::Testnet,
            shekyl_address::Network::Stagenet => Network::Stagenet,
        }
    }
}

impl Network {
    pub fn default_rpc_url(self) -> String {
        let port = match self {
            Network::Mainnet => 11029,
            Network::Testnet => 12029,
            Network::Stagenet => 13029,
        };
        format!("http://127.0.0.1:{port}")
    }
}

pub struct AppState {
    /// The open wallet, if any.  Mobile is single-wallet by design.
    pub wallet: Arc<RwLock<Option<Wallet>>>,
    /// Daemon URL (base — no `/json_rpc` suffix; simple-request-rpc appends per route).
    pub daemon_url: Arc<RwLock<String>>,
    /// The network the user selected.  Drives address HRP and default RPC port.
    pub network: Arc<RwLock<Network>>,
}

impl AppState {
    pub fn new() -> Self {
        let net = Network::Testnet;
        Self {
            wallet: Arc::new(RwLock::new(None)),
            daemon_url: Arc::new(RwLock::new(net.default_rpc_url())),
            network: Arc::new(RwLock::new(net)),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
