// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { DaemonStatus, NetworkType } from "../types/daemon";
import { DaemonCtx } from "./useDaemon";
import type { DaemonContextValue } from "./daemonState";

const POLL_INTERVAL_MS = 10_000;

export function DaemonProvider({ children }: { children: React.ReactNode }) {
  const [status, setStatus] = useState<DaemonStatus | null>(null);

  const poll = useCallback(async () => {
    try {
      const s = await invoke<DaemonStatus>("get_daemon_status");
      setStatus(s);
    } catch (e) {
      console.warn("get_daemon_status failed", e);
      setStatus((prev) => (prev ? { ...prev, connected: false } : null));
    }
  }, []);

  useEffect(() => {
    void poll();
    const id = setInterval(poll, POLL_INTERVAL_MS);
    return () => clearInterval(id);
  }, [poll]);

  const value = useMemo<DaemonContextValue>(
    () => ({
      status,
      async setDaemonUrl(url: string, network: NetworkType) {
        await invoke("set_daemon_url", { url, network });
        await poll();
      },
    }),
    [status, poll],
  );

  return <DaemonCtx.Provider value={value}>{children}</DaemonCtx.Provider>;
}
