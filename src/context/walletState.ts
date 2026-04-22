// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import type {
  Balance,
  NetworkType,
  SyncProgress,
  TxRecord,
  WalletPhase,
} from "../types/daemon";

export interface WalletContextValue {
  phase: WalletPhase;
  network: NetworkType | null;
  balance: Balance | null;
  transactions: TxRecord[];
  syncProgress: SyncProgress | null;
  primaryAddress: string | null;

  refresh: () => Promise<void>;

  createRandomWallet: (network: NetworkType) => Promise<void>;
  importFromHex: (args: HexKeyImport) => Promise<void>;
  unlock: (pin: string) => Promise<void>;
  lock: () => Promise<void>;
  closeWallet: () => Promise<void>;
}

export interface HexKeyImport {
  view_sec: string;
  spend_sec: string;
  x25519_sk: string;
  ml_kem_dk: string;
  pqc_sk: string;
  network: NetworkType;
}
