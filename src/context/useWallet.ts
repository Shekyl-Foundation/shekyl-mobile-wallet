// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { createContext, useContext } from "react";
import type { WalletContextValue } from "./walletState";

export const WalletCtx = createContext<WalletContextValue | null>(null);

export function useWallet(): WalletContextValue {
  const v = useContext(WalletCtx);
  if (!v) throw new Error("useWallet must be used inside <WalletProvider>");
  return v;
}
