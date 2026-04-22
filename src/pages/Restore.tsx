// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { ArrowLeft } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { useWallet } from "../context/useWallet";
import type { NetworkType } from "../types/daemon";

interface FormState {
  view_sec: string;
  spend_sec: string;
  x25519_sk: string;
  ml_kem_dk: string;
  ml_kem_ek: string;
  pqc_sk: string;
  network: NetworkType;
  pin: string;
}

const initial: FormState = {
  view_sec: "",
  spend_sec: "",
  x25519_sk: "",
  ml_kem_dk: "",
  ml_kem_ek: "",
  pqc_sk: "",
  network: "testnet",
  pin: "",
};

export default function Restore() {
  const nav = useNavigate();
  const { refresh } = useWallet();
  const [form, setForm] = useState<FormState>(initial);
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  function update<K extends keyof FormState>(k: K, v: FormState[K]) {
    setForm((f) => ({ ...f, [k]: v }));
  }

  async function submit() {
    setErr(null);
    setBusy(true);
    try {
      await invoke("import_wallet_from_hex_keys", { args: form });
      await refresh();
    } catch (e) {
      setErr(String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="min-h-screen bg-purple-900 px-6 py-10">
      <button
        className="btn btn-ghost mb-6 -ml-3"
        onClick={() => nav(-1)}
      >
        <ArrowLeft className="h-4 w-4" />
        Back
      </button>

      <h1 className="mb-2 text-xl font-bold text-white">Restore from hex keys</h1>
      <p className="mb-6 text-sm text-purple-300">
        Paste the six hex components exported from your desktop wallet. Secrets
        never leave this device.
      </p>

      <div className="card space-y-3">
        {(
          [
            ["view_sec", "View secret (32 B hex)"],
            ["spend_sec", "Spend secret (32 B hex)"],
            ["x25519_sk", "X25519 secret (32 B hex)"],
            ["ml_kem_dk", "ML-KEM decap key (2400 B hex)"],
            ["ml_kem_ek", "ML-KEM encap key (1184 B hex)"],
            ["pqc_sk", "PQC signing secret (canonical hex)"],
          ] as const
        ).map(([key, label]) => (
          <div key={key}>
            <label className="text-[11px] font-semibold uppercase tracking-wider text-purple-300">
              {label}
            </label>
            <textarea
              className="input mt-1 h-20 resize-none font-mono text-xs"
              value={form[key]}
              onChange={(e) => update(key, e.target.value.trim())}
              spellCheck={false}
            />
          </div>
        ))}

        <div>
          <label className="text-[11px] font-semibold uppercase tracking-wider text-purple-300">
            Network
          </label>
          <select
            className="input mt-1"
            value={form.network}
            onChange={(e) => update("network", e.target.value as NetworkType)}
          >
            <option value="testnet">Testnet</option>
            <option value="stagenet">Stagenet</option>
            <option value="mainnet">Mainnet</option>
          </select>
        </div>

        <div>
          <label className="text-[11px] font-semibold uppercase tracking-wider text-purple-300">
            New wallet PIN
          </label>
          <input
            className="input mt-1"
            type="password"
            inputMode="numeric"
            autoComplete="new-password"
            value={form.pin}
            onChange={(e) => update("pin", e.target.value)}
          />
        </div>

        {err ? <p className="text-xs text-red-300">{err}</p> : null}

        <button
          className="btn btn-primary w-full"
          disabled={busy}
          onClick={submit}
        >
          Restore wallet
        </button>
      </div>
    </div>
  );
}
