// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { AlertTriangle, Send as SendIcon } from "lucide-react";
import { parseSklToAtomic } from "../lib/format";

type Priority = 0 | 1 | 2 | 3;

const PRIORITY_LABEL: Record<Priority, string> = {
  0: "Unimportant",
  1: "Normal",
  2: "Elevated",
  3: "Priority",
};

export default function Send() {
  const [dest, setDest] = useState("");
  const [amount, setAmount] = useState("");
  const [priority, setPriority] = useState<Priority>(1);
  const [busy, setBusy] = useState(false);
  const [fee, setFee] = useState<number | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [okHash, setOkHash] = useState<string | null>(null);

  async function estimate() {
    setErr(null);
    try {
      const f = await invoke<number>("estimate_fee", { priority });
      setFee(f);
    } catch (e) {
      setErr(String(e));
    }
  }

  async function submit() {
    setErr(null);
    setOkHash(null);

    const atomic = parseSklToAtomic(amount);
    if (!dest || atomic === null || atomic <= 0) {
      setErr("Enter a destination and a positive SKL amount.");
      return;
    }
    setBusy(true);
    try {
      const h = await invoke<string>("transfer", {
        destination: dest,
        atomicAmount: atomic,
        priority,
      });
      setOkHash(h);
    } catch (e) {
      setErr(String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="space-y-4">
      <div className="card space-y-4">
        <div>
          <label className="text-xs font-semibold text-purple-300">
            Destination
          </label>
          <textarea
            className="input mt-1 h-20 resize-none font-mono text-xs"
            placeholder="shekyl1… / sklpa1… / sklpb1…"
            value={dest}
            onChange={(e) => setDest(e.target.value.trim())}
            spellCheck={false}
          />
        </div>

        <div>
          <label className="text-xs font-semibold text-purple-300">
            Amount (SKL)
          </label>
          <input
            className="input mt-1"
            type="number"
            inputMode="decimal"
            step="0.000000001"
            min="0"
            placeholder="0.000000000"
            value={amount}
            onChange={(e) => setAmount(e.target.value)}
          />
        </div>

        <div>
          <label className="text-xs font-semibold text-purple-300">Priority</label>
          <div className="mt-1 grid grid-cols-4 gap-1 rounded-lg bg-purple-800 p-1">
            {([0, 1, 2, 3] as Priority[]).map((p) => (
              <button
                key={p}
                onClick={() => {
                  setPriority(p);
                  void estimate();
                }}
                className={`rounded-md px-2 py-2 text-xs font-semibold transition-colors ${
                  priority === p
                    ? "bg-gold-500 text-purple-900"
                    : "text-purple-200 hover:bg-purple-700"
                }`}
              >
                {PRIORITY_LABEL[p]}
              </button>
            ))}
          </div>
        </div>

        <button className="btn btn-ghost w-full" onClick={estimate}>
          Estimate fee
        </button>
        {fee !== null ? (
          <p className="text-xs text-purple-200">
            Estimated fee:{" "}
            <span className="font-semibold text-gold-400 tabular-nums">
              {(fee / 1e9).toFixed(6)} SKL
            </span>
          </p>
        ) : null}
      </div>

      <div className="card flex gap-2 border-amber-500/40 bg-amber-500/10">
        <AlertTriangle className="h-4 w-4 shrink-0 text-amber-300" />
        <p className="text-xs text-amber-200">
          On-device FCMP++ signing is not wired into the v1 mobile example.
          Pair with a desktop wallet to sign transactions — see{" "}
          <span className="font-mono">docs/ARCHITECTURE.md</span>.
        </p>
      </div>

      {err ? <p className="text-sm text-red-300">{err}</p> : null}
      {okHash ? (
        <p className="text-sm text-emerald-300">
          Broadcast: <span className="font-mono break-all">{okHash}</span>
        </p>
      ) : null}

      <button
        className="btn btn-primary w-full"
        disabled={busy}
        onClick={submit}
      >
        <SendIcon className="h-4 w-4" />
        Send
      </button>
    </div>
  );
}
