// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

export type NetworkType = "mainnet" | "testnet" | "stagenet";

export type WalletPhase = "loading" | "no_wallet" | "unlock" | "ready";

export interface DaemonStatus {
  connected: boolean;
  url: string;
  network: NetworkType;
  height: number;
  target_height: number;
}

export interface Balance {
  total: number;
  unlocked: number;
  staked: number;
  locked: number;
}

export interface TxRecord {
  tx_hash: string;
  direction: "in" | "out";
  amount: number;
  height: number | null;
  timestamp: number | null;
  confirmations: number;
}

export interface SyncProgress {
  height: number;
  daemon_height: number;
  outputs_found: number;
  spends_detected: number;
}

export interface WalletStatus {
  phase: WalletPhase;
  network: NetworkType | null;
  height: number;
  daemon_connected: boolean;
}
