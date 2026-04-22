// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { Link } from "react-router-dom";
import { ArrowDownToLine, ArrowUpFromLine, Loader2 } from "lucide-react";
import BalanceCard from "../components/BalanceCard";
import { useWallet } from "../context/useWallet";
import { useDaemon } from "../context/useDaemon";

export default function Dashboard() {
  const { syncProgress, transactions } = useWallet();
  const { status } = useDaemon();

  const pct = (() => {
    if (!syncProgress || !status?.target_height) return null;
    if (status.target_height === 0) return null;
    return Math.min(100, (syncProgress.height / status.target_height) * 100);
  })();

  return (
    <div className="space-y-4">
      <BalanceCard />

      {pct !== null && pct < 100 ? (
        <div className="card flex items-center gap-3">
          <Loader2 className="h-4 w-4 animate-spin text-gold-400" />
          <div className="flex-1">
            <p className="text-xs text-purple-200">
              Syncing block {syncProgress?.height.toLocaleString() ?? "?"} /{" "}
              {status?.target_height.toLocaleString() ?? "?"}
            </p>
            <div className="mt-1 h-1.5 w-full rounded-full bg-purple-700/50">
              <div
                className="h-full rounded-full bg-gold-500 transition-all"
                style={{ width: `${pct.toFixed(1)}%` }}
              />
            </div>
          </div>
        </div>
      ) : null}

      <div className="grid grid-cols-2 gap-3">
        <Link to="/receive" className="btn btn-secondary">
          <ArrowDownToLine className="h-4 w-4" />
          Receive
        </Link>
        <Link to="/send" className="btn btn-primary">
          <ArrowUpFromLine className="h-4 w-4" />
          Send
        </Link>
      </div>

      <section>
        <h2 className="mb-2 px-1 text-xs font-semibold uppercase tracking-wider text-purple-300">
          Recent activity
        </h2>
        {transactions.length === 0 ? (
          <div className="card text-center text-sm text-purple-300">
            No transactions yet.
          </div>
        ) : (
          <ul className="space-y-2">
            {transactions.map((tx) => (
              <li key={tx.tx_hash} className="card py-3">
                <div className="flex items-baseline justify-between gap-2">
                  <span className="text-xs font-semibold text-white">
                    {tx.direction === "in" ? "Received" : "Sent"}
                  </span>
                  <span className="text-sm font-semibold text-gold-400 tabular-nums">
                    {tx.direction === "in" ? "+" : "-"}
                    {(tx.amount / 1e9).toFixed(6)} SKL
                  </span>
                </div>
                <p className="text-[10px] text-purple-300 font-mono">
                  {tx.tx_hash.slice(0, 16)}…{tx.tx_hash.slice(-8)}
                </p>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
