import React from "react";
import "@fontsource-variable/inter";
import { isTauri } from "@tauri-apps/api/core";
import ReactDOM from "react-dom/client";
import { App } from "./App";
import type { Factory } from "./api/factory";
import { connectToServer } from "./api/server-connection";
import { effectiveSettings, readSettings, serverAddress } from "./api/settings";
import { createTauriNotifications } from "./api/system-notifications";
import { FactoryProvider } from "./app/factory-context";
import { createWaitingNotifier, type WaitingNotifier } from "./app/waiting-notifier";

/** Where the app is put together: which factory it talks to, and whether it
 * notifies. `VITE_FACTORY=fake` runs it on sample data in memory, with no
 * server and no notifications: for working on the screens. The check is
 * decided when building, so a normal build leaves the fake out. Otherwise
 * it talks to the server in the settings (changing it reloads the app),
 * and notifies in the desktop app's window only. */
if (import.meta.env.VITE_FACTORY === "fake") {
  void import("./api/demo-factory").then(({ createDemoFactory }) => start(createDemoFactory(), null));
} else {
  const server = connectToServer(serverAddress(effectiveSettings(readSettings())));
  start(server.factory, isTauri() ? createWaitingNotifier(server.events, server.factory, createTauriNotifications()) : null);
}

function start(factory: Factory, notifier: WaitingNotifier | null): void {
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <FactoryProvider factory={factory}>
        <App notifier={notifier} />
      </FactoryProvider>
    </React.StrictMode>,
  );
}
