// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { useMemo, useState } from "react";
import { QRCodeSVG } from "qrcode.react";
import { Copy, Check } from "lucide-react";
import { useWallet } from "../context/useWallet";

export default function Receive() {
  const { primaryAddress } = useWallet();
  const [copied, setCopied] = useState(false);

  const display = useMemo(() => {
    if (!primaryAddress) return "";
    const parts = primaryAddress.split("/");
    return parts[0] ?? primaryAddress;
  }, [primaryAddress]);

  async function copy() {
    if (!primaryAddress) return;
    try {
      await navigator.clipboard.writeText(primaryAddress);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      /* ignore */
    }
  }

  if (!primaryAddress) {
    return (
      <div className="card text-center text-sm text-purple-300">
        Generating address…
      </div>
    );
  }

  return (
    <div className="space-y-4">
      <div className="card flex flex-col items-center gap-4">
        <div className="rounded-xl bg-white p-4">
          <QRCodeSVG value={primaryAddress} size={220} level="Q" />
        </div>
        <div className="w-full space-y-1">
          <p className="text-[10px] uppercase tracking-wider text-purple-300">
            Classical segment
          </p>
          <p className="break-all font-mono text-[11px] text-white">{display}</p>
          <p className="text-[10px] text-purple-400">
            Full address (with PQC segments) encoded in QR.
          </p>
        </div>
      </div>

      <button onClick={copy} className="btn btn-secondary w-full">
        {copied ? (
          <>
            <Check className="h-4 w-4" /> Copied
          </>
        ) : (
          <>
            <Copy className="h-4 w-4" /> Copy full address
          </>
        )}
      </button>
    </div>
  );
}
