// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { AlertTriangle, FlaskConical } from "lucide-react";
import { useDaemon } from "../context/useDaemon";

export default function TestnetBanner() {
  const { status } = useDaemon();
  if (!status || status.network === "mainnet") return null;

  const isTestnet = status.network === "testnet";

  return (
    <div
      className={`flex items-center justify-center gap-2 px-3 py-1.5 text-[11px] font-semibold ${
        isTestnet
          ? "bg-amber-500/20 text-amber-300"
          : "bg-blue-500/20 text-blue-300"
      }`}
    >
      {isTestnet ? (
        <>
          <AlertTriangle className="h-3.5 w-3.5" />
          <span>TestNet — example wallet, do not use for real funds</span>
        </>
      ) : (
        <>
          <FlaskConical className="h-3.5 w-3.5" />
          <span>StageNet — integration testing</span>
        </>
      )}
    </div>
  );
}
