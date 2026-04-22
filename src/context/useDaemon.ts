// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { createContext, useContext } from "react";
import type { DaemonContextValue } from "./daemonState";

export const DaemonCtx = createContext<DaemonContextValue | null>(null);

export function useDaemon(): DaemonContextValue {
  const v = useContext(DaemonCtx);
  if (!v) throw new Error("useDaemon must be used inside <DaemonProvider>");
  return v;
}
