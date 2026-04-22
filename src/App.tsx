// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

import { Routes, Route, Navigate } from "react-router-dom";
import { WalletProvider } from "./context/WalletContext";
import { DaemonProvider } from "./context/DaemonContext";
import { useWallet } from "./context/useWallet";
import Layout from "./components/Layout";
import LoadingScreen from "./components/LoadingScreen";
import Welcome from "./pages/Welcome";
import Restore from "./pages/Restore";
import Unlock from "./pages/Unlock";
import Dashboard from "./pages/Dashboard";
import Receive from "./pages/Receive";
import Send from "./pages/Send";
import Transactions from "./pages/Transactions";
import Settings from "./pages/Settings";

export default function App() {
  return (
    <WalletProvider>
      <WalletGate />
    </WalletProvider>
  );
}

function WalletGate() {
  const { phase } = useWallet();

  switch (phase) {
    case "loading":
      return <LoadingScreen />;
    case "no_wallet":
      return (
        <Routes>
          <Route index element={<Welcome />} />
          <Route path="restore" element={<Restore />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      );
    case "unlock":
      return (
        <Routes>
          <Route index element={<Unlock />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      );
    case "ready":
      return (
        <DaemonProvider>
          <Routes>
            <Route element={<Layout />}>
              <Route index element={<Dashboard />} />
              <Route path="receive" element={<Receive />} />
              <Route path="send" element={<Send />} />
              <Route path="transactions" element={<Transactions />} />
              <Route path="settings" element={<Settings />} />
            </Route>
            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        </DaemonProvider>
      );
  }
}
