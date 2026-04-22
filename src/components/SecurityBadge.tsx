// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { ShieldCheck, ShieldAlert } from "lucide-react";
import { useDaemon } from "../context/useDaemon";

export default function SecurityBadge() {
  const { status } = useDaemon();
  const connected = !!status?.connected;

  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-[10px] font-semibold ${
        connected
          ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
          : "border-amber-500/30 bg-amber-500/10 text-amber-300"
      }`}
      title={connected ? "Connected to daemon over rustls" : "Not connected"}
    >
      {connected ? (
        <ShieldCheck className="h-3 w-3" />
      ) : (
        <ShieldAlert className="h-3 w-3" />
      )}
      {connected ? "Secure RPC" : "Offline"}
    </span>
  );
}
