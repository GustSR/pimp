import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { SettingsPanel } from "./components/SettingsPanel";
import { HelpWindow } from "./views/HelpWindow";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./components/ContextMenu.css";

// Mesmo index.html para as três janelas; a URL escolhe a tela.
const view = new URLSearchParams(window.location.search).get("view");

// Janelas de configurações e ajuda: fundo sólido e cantos retos, para não aparecer branco nas bordas
if (view === "settings" || view === "help") {
  document.documentElement.classList.add("sub-window");
}

function closeSelf() {
  getCurrentWindow().close().catch(() => undefined);
}

function Root() {
  if (view === "settings") {
    return <SettingsPanel onClose={closeSelf} />;
  }
  if (view === "help") {
    return <HelpWindow />;
  }
  return <App />;
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>,
);
