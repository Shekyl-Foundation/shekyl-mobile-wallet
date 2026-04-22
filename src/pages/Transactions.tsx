// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useWallet } from "../context/useWallet";
import { formatSkl, truncateHex } from "../lib/format";

export default function Transactions() {
  const { transactions } = useWallet();
  if (transactions.length === 0) {
    return (
      <div className="card text-center text-sm text-purple-300">
        No transactions yet.
      </div>
    );
  }
  return (
    <ul className="space-y-2">
      {transactions.map((tx) => (
        <li key={tx.tx_hash} className="card">
          <div className="flex items-baseline justify-between gap-2">
            <span className="text-xs font-semibold text-white">
              {tx.direction === "in" ? "Received" : "Sent"}
            </span>
            <span className="text-sm font-semibold text-gold-400 tabular-nums">
              {tx.direction === "in" ? "+" : "-"}
              {formatSkl(tx.amount)} SKL
            </span>
          </div>
          <p className="text-[10px] text-purple-300 font-mono">
            {truncateHex(tx.tx_hash)}
          </p>
          {tx.height ? (
            <p className="text-[10px] text-purple-400">
              Block {tx.height.toLocaleString()} · {tx.confirmations} confirmations
            </p>
          ) : (
            <p className="text-[10px] text-amber-300">Pending</p>
          )}
        </li>
      ))}
    </ul>
  );
}
