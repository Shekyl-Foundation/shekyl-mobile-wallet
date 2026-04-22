// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

//! Thin wrapper around [`shekyl_simple_request_rpc::SimpleRequestRpc`].
//!
//! The mobile wallet needs a *small* slice of daemon RPC functionality —
//! height, current network, fee estimate, and transaction broadcast.  Block
//! fetching is delegated to [`crate::wallet::WalletService`] which calls
//! [`shekyl_rpc::Rpc::get_scannable_block_by_number`] directly through the
//! sync loop.

use serde::Deserialize;

use shekyl_rpc::{Rpc, RpcError};
use shekyl_simple_request_rpc::SimpleRequestRpc;

use crate::state::Network;

/// Open a fresh RPC connection to the given URL.
pub async fn connect(url: &str) -> Result<SimpleRequestRpc, RpcError> {
    SimpleRequestRpc::new(url.to_string()).await
}

/// Minimal daemon status snapshot exposed to the UI.
#[derive(Debug, Clone)]
pub struct DaemonSnapshot {
    pub connected: bool,
    pub url: String,
    pub network: Network,
    pub height: u64,
    pub target_height: u64,
}

#[derive(Debug, Deserialize)]
struct InfoResponse {
    #[serde(default)]
    height: u64,
    #[serde(default)]
    target_height: u64,
    #[serde(default)]
    mainnet: bool,
    #[serde(default)]
    testnet: bool,
    #[serde(default)]
    stagenet: bool,
}

#[derive(Debug, Deserialize)]
struct GetInfoResult {
    #[serde(flatten)]
    info: InfoResponse,
}

/// Hit `/get_info` (unrestricted field subset) to resolve the connected
/// daemon's height, target height, and network.
pub async fn snapshot(rpc: &SimpleRequestRpc, url: &str) -> Result<DaemonSnapshot, RpcError> {
    let info: GetInfoResult = rpc.json_rpc_call("get_info", None).await?;
    let network = if info.info.mainnet {
        Network::Mainnet
    } else if info.info.testnet {
        Network::Testnet
    } else if info.info.stagenet {
        Network::Stagenet
    } else {
        // Fall back to testnet — seed nodes for the mobile example default here.
        Network::Testnet
    };
    let height = info.info.height;
    let target = info.info.target_height.max(height);
    Ok(DaemonSnapshot {
        connected: true,
        url: url.to_string(),
        network,
        height,
        target_height: target,
    })
}
