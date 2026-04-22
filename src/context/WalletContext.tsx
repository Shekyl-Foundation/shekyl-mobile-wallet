// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  Balance,
  NetworkType,
  SyncProgress,
  TxRecord,
  WalletPhase,
  WalletStatus,
} from "../types/daemon";
import { WalletCtx } from "./useWallet";
import type { HexKeyImport, WalletContextValue } from "./walletState";

export function WalletProvider({ children }: { children: React.ReactNode }) {
  const [phase, setPhase] = useState<WalletPhase>("loading");
  const [network, setNetwork] = useState<NetworkType | null>(null);
  const [balance, setBalance] = useState<Balance | null>(null);
  const [transactions, setTransactions] = useState<TxRecord[]>([]);
  const [syncProgress, setSyncProgress] = useState<SyncProgress | null>(null);
  const [primaryAddress, setPrimaryAddress] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const st = await invoke<WalletStatus>("get_wallet_status");
      setPhase(st.phase);
      setNetwork(st.network);

      if (st.phase === "ready") {
        const [bal, txs, addr] = await Promise.all([
          invoke<Balance>("get_balance"),
          invoke<TxRecord[]>("get_transactions", { offset: 0, limit: 20 }),
          invoke<string>("get_address", { account: 0, subaddress: 0 }),
        ]);
        setBalance(bal);
        setTransactions(txs);
        setPrimaryAddress(addr);
      } else {
        setBalance(null);
        setTransactions([]);
        setPrimaryAddress(null);
      }
    } catch (e) {
      console.error("wallet refresh failed", e);
      setPhase("no_wallet");
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    const unsub = Promise.all([
      listen<SyncProgress>("sync-progress", (ev) => {
        setSyncProgress(ev.payload);
      }),
      listen<void>("wallet-state-changed", () => {
        void refresh();
      }),
    ]);
    return () => {
      void unsub.then((arr) => arr.forEach((u) => u()));
    };
  }, [refresh]);

  const value = useMemo<WalletContextValue>(
    () => ({
      phase,
      network,
      balance,
      transactions,
      syncProgress,
      primaryAddress,
      refresh,
      async createRandomWallet(net: NetworkType) {
        await invoke("create_wallet_random", { network: net });
        await refresh();
      },
      async importFromHex(args: HexKeyImport) {
        await invoke("import_wallet_from_hex_keys", { args });
        await refresh();
      },
      async unlock(pin: string) {
        await invoke("unlock", { pin });
        await refresh();
      },
      async lock() {
        await invoke("lock");
        await refresh();
      },
      async closeWallet() {
        await invoke("close_wallet");
        await refresh();
      },
    }),
    [phase, network, balance, transactions, syncProgress, primaryAddress, refresh],
  );

  return <WalletCtx.Provider value={value}>{children}</WalletCtx.Provider>;
}
