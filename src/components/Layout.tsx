// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { Outlet } from "react-router-dom";
import Header from "./Header";
import BottomNav from "./BottomNav";
import TestnetBanner from "./TestnetBanner";

export default function Layout() {
  return (
    <div className="flex min-h-screen flex-col">
      <Header />
      <TestnetBanner />
      <main
        className="mx-auto w-full max-w-screen-sm flex-1 overflow-y-auto px-4 pb-24 pt-4"
        style={{ paddingBottom: "calc(env(safe-area-inset-bottom) + 5rem)" }}
      >
        <Outlet />
      </main>
      <BottomNav />
    </div>
  );
}
