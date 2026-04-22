// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useState } from "react";
import { Lock } from "lucide-react";
import { useWallet } from "../context/useWallet";

export default function Unlock() {
  const { unlock, closeWallet } = useWallet();
  const [pin, setPin] = useState("");
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    setBusy(true);
    setErr(null);
    try {
      await unlock(pin);
    } catch (ex) {
      setErr(String(ex));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-6 bg-purple-900 px-6">
      <div className="flex h-16 w-16 items-center justify-center rounded-2xl bg-gold-500/20">
        <Lock className="h-8 w-8 text-gold-400" />
      </div>
      <h1 className="text-xl font-bold text-white">Unlock wallet</h1>

      <form onSubmit={submit} className="card w-full max-w-sm space-y-4">
        <input
          className="input"
          type="password"
          inputMode="numeric"
          autoComplete="current-password"
          placeholder="PIN"
          value={pin}
          onChange={(e) => setPin(e.target.value)}
          autoFocus
        />
        {err ? <p className="text-xs text-red-300">{err}</p> : null}
        <button className="btn btn-primary w-full" disabled={busy}>
          Unlock
        </button>
      </form>

      <button
        className="btn btn-ghost text-xs"
        onClick={() => {
          if (
            window.confirm(
              "Delete local wallet data? You'll need your hex keys to restore.",
            )
          ) {
            void closeWallet();
          }
        }}
      >
        Erase this wallet
      </button>
    </div>
  );
}
