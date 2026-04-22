// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useEffect, useState } from "react";
import { LogOut, Server, Trash2 } from "lucide-react";
import { useDaemon } from "../context/useDaemon";
import { useWallet } from "../context/useWallet";
import type { NetworkType } from "../types/daemon";

export default function Settings() {
  const { status, setDaemonUrl } = useDaemon();
  const { lock, closeWallet } = useWallet();
  const [url, setUrl] = useState(status?.url ?? "");
  const [network, setNetwork] = useState<NetworkType>(status?.network ?? "testnet");
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  useEffect(() => {
    if (status?.url) setUrl(status.url);
    if (status?.network) setNetwork(status.network);
  }, [status?.url, status?.network]);

  async function save() {
    setBusy(true);
    setErr(null);
    try {
      await setDaemonUrl(url, network);
    } catch (e) {
      setErr(String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="space-y-6">
      <section className="card space-y-3">
        <div className="flex items-center gap-2">
          <Server className="h-4 w-4 text-gold-400" />
          <h2 className="text-sm font-semibold text-white">Daemon</h2>
        </div>
        <div>
          <label className="text-[11px] uppercase tracking-wider text-purple-300">
            RPC URL
          </label>
          <input
            className="input mt-1"
            type="url"
            inputMode="url"
            placeholder="http://127.0.0.1:11029"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
          />
        </div>
        <div>
          <label className="text-[11px] uppercase tracking-wider text-purple-300">
            Network
          </label>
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
        {err ? <p className="text-xs text-red-300">{err}</p> : null}
        <button className="btn btn-primary w-full" disabled={busy} onClick={save}>
          Save daemon settings
        </button>
      </section>

      <section className="card space-y-3">
        <h2 className="text-sm font-semibold text-white">Security</h2>
        <p className="text-xs text-purple-300">
          Secrets are stored on-device, encrypted with a key derived from your
          PIN. FOLLOWUP: switch the KEK to Android Keystore /
          biometric-gated unwrap on real device builds.
        </p>
        <button className="btn btn-secondary w-full" onClick={() => void lock()}>
          <LogOut className="h-4 w-4" />
          Lock wallet
        </button>
        <button
          className="btn btn-danger w-full"
          onClick={() => {
            if (
              window.confirm(
                "Permanently erase local wallet data? You'll need your hex keys to restore.",
              )
            ) {
              void closeWallet();
            }
          }}
        >
          <Trash2 className="h-4 w-4" />
          Erase wallet from this device
        </button>
      </section>

      <p className="text-center text-[10px] text-purple-400">
        Shekyl Mobile v{__APP_VERSION__} · example wallet · testnet default
      </p>
    </div>
  );
}
