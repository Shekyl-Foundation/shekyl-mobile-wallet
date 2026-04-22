// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useDaemon } from "../context/useDaemon";
import NetworkBadge from "./NetworkBadge";
import SecurityBadge from "./SecurityBadge";

export default function Header() {
  const { status } = useDaemon();
  const height = status?.height ?? 0;
  const target = status?.target_height ?? 0;
  const behind = Math.max(0, target - height);

  return (
    <header
      className="sticky top-0 z-20 border-b border-purple-700/60 bg-purple-900/95 backdrop-blur-md"
      style={{ paddingTop: "env(safe-area-inset-top)" }}
    >
      <div className="flex items-center justify-between px-4 py-3">
        <div className="flex items-center gap-2">
          <span className="text-sm font-bold tracking-wide text-gold-400">
            Shekyl Mobile
          </span>
          {status?.network ? <NetworkBadge network={status.network} /> : null}
        </div>
        <div className="flex items-center gap-2">
          {behind > 0 ? (
            <span className="text-[11px] text-amber-300 tabular-nums">
              {behind.toLocaleString()} blocks behind
            </span>
          ) : null}
          <SecurityBadge />
        </div>
      </div>
    </header>
  );
}
