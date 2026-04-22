// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { ShieldCheck } from "lucide-react";
import { formatSkl } from "../lib/format";
import { useWallet } from "../context/useWallet";

export default function BalanceCard() {
  const { balance } = useWallet();

  const total = balance ? formatSkl(balance.total) : "—";
  const unlocked = balance ? formatSkl(balance.unlocked) : "—";
  const locked = balance ? formatSkl(balance.locked) : "—";

  return (
    <div className="card space-y-4">
      <div className="flex items-center gap-3">
        <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-gold-500/20">
          <ShieldCheck className="h-5 w-5 text-gold-400" />
        </div>
        <div>
          <p className="text-xs text-purple-300">Total Balance</p>
          <p className="text-2xl font-bold text-gold-400 tabular-nums">
            {total} <span className="text-base text-gold-300">SKL</span>
          </p>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-4 border-t border-purple-700/50 pt-4">
        <div>
          <p className="text-xs text-purple-300">Unlocked</p>
          <p className="text-sm font-semibold text-white tabular-nums">{unlocked} SKL</p>
        </div>
        <div>
          <p className="text-xs text-purple-300">Locked</p>
          <p className="text-sm font-semibold text-white tabular-nums">{locked} SKL</p>
        </div>
      </div>
    </div>
  );
}
