// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { NavLink } from "react-router-dom";
import { Home, ArrowDownToLine, ArrowUpFromLine, Settings as Cog } from "lucide-react";

interface Tab {
  to: string;
  label: string;
  Icon: typeof Home;
  end?: boolean;
}

const tabs: Tab[] = [
  { to: "/", label: "Home", Icon: Home, end: true },
  { to: "/receive", label: "Receive", Icon: ArrowDownToLine },
  { to: "/send", label: "Send", Icon: ArrowUpFromLine },
  { to: "/settings", label: "Settings", Icon: Cog },
];

export default function BottomNav() {
  return (
    <nav
      className="fixed inset-x-0 bottom-0 z-30 border-t border-purple-700/60 bg-purple-900/95 backdrop-blur-md"
      style={{ paddingBottom: "env(safe-area-inset-bottom)" }}
    >
      <ul className="mx-auto flex max-w-screen-sm items-stretch justify-around">
        {tabs.map(({ to, label, Icon, end }) => (
          <li key={to} className="flex-1">
            <NavLink
              to={to}
              end={end}
              className={({ isActive }) =>
                `flex flex-col items-center gap-1 py-2.5 text-[11px] font-medium transition-colors ${
                  isActive ? "text-gold-400" : "text-purple-300 hover:text-white"
                }`
              }
            >
              <Icon className="h-5 w-5" />
              {label}
            </NavLink>
          </li>
        ))}
      </ul>
    </nav>
  );
}
