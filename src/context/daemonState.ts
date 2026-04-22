// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import type { DaemonStatus, NetworkType } from "../types/daemon";

export interface DaemonContextValue {
  status: DaemonStatus | null;
  setDaemonUrl: (url: string, network: NetworkType) => Promise<void>;
}
