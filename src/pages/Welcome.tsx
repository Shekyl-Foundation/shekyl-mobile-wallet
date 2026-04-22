// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import { ShieldCheck, Download, Sparkles } from "lucide-react";
import { useWallet } from "../context/useWallet";
import type { NetworkType } from "../types/daemon";

export default function Welcome() {
  const nav = useNavigate();
  const { refresh } = useWallet();
  const [network, setNetwork] = useState<NetworkType>("testnet");
  const [pin, setPin] = useState("");
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  async function onCreate() {
    if (pin.length < 4) {
      setErr("Use at least 4 digits for your PIN.");
      return;
    }
    setErr(null);
    setBusy(true);
    try {
      await invoke("create_wallet_random", { network, pin });
      await refresh();
    } catch (e) {
      setErr(String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-6 px-6 py-12 bg-purple-900">
      <div className="flex h-20 w-20 items-center justify-center rounded-3xl bg-gold-500/20">
        <ShieldCheck className="h-10 w-10 text-gold-400" />
      </div>

      <div className="space-y-2 text-center">
        <h1 className="text-2xl font-bold text-white">Welcome to Shekyl Mobile</h1>
        <p className="text-sm text-purple-200">
          Example wallet. Testnet by default.
        </p>
      </div>

      <div className="card w-full max-w-sm space-y-4">
        <div>
          <label className="text-xs font-semibold text-purple-200">Network</label>
          <select
            className="input mt-1"
            value={network}
            onChange={(e) => setNetwork(e.target.value as NetworkType)}
          >
            <option value="testnet">Testnet</option>
            <option value="stagenet">Stagenet</option>
            <option value="mainnet">Mainnet</option>
          </select>
        </div>

        <div>
          <label className="text-xs font-semibold text-purple-200">
            Wallet PIN
          </label>
          <input
            className="input mt-1"
            type="password"
            inputMode="numeric"
            autoComplete="new-password"
            placeholder="Choose a PIN"
            value={pin}
            onChange={(e) => setPin(e.target.value)}
          />
        </div>

        {err ? <p className="text-xs text-red-300">{err}</p> : null}

        <button
          className="btn btn-primary w-full"
          onClick={onCreate}
          disabled={busy}
        >
          <Sparkles className="h-4 w-4" />
          Create new wallet
        </button>
      </div>

      <button
        className="btn btn-ghost"
        onClick={() => nav("/restore")}
      >
        <Download className="h-4 w-4" />
        Restore from hex keys
      </button>
    </div>
  );
}
