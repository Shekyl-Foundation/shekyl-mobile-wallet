// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

const ATOMIC_DIVISOR = 1e9;

export function formatSkl(atomic: number, precision: 6 | 9 = 6): string {
  const value = atomic / ATOMIC_DIVISOR;
  const factor = Math.pow(10, precision);
  const truncated = Math.trunc(value * factor) / factor;
  return truncated.toFixed(precision);
}

export function formatSklCompact(atomic: number): string {
  const value = atomic / ATOMIC_DIVISOR;
  if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(2)}M`;
  if (value >= 1_000) return `${(value / 1_000).toFixed(2)}K`;
  return formatSkl(atomic);
}

export function parseSklToAtomic(input: string): number | null {
  const n = Number(input);
  if (!Number.isFinite(n) || n < 0) return null;
  return Math.round(n * ATOMIC_DIVISOR);
}

export function truncateHex(h: string, lead = 8, tail = 8): string {
  if (h.length <= lead + tail + 1) return h;
  return `${h.slice(0, lead)}…${h.slice(-tail)}`;
}
