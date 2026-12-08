import React from "react";
import "@fontsource-variable/inter";
import { isTauri } from "@tauri-apps/api/core";
import ReactDOM from "react-dom/client";
import { App } from "./App";
import { systemClock } from "./api/clock";
import type { Factory } from "./api/factory";
import { connectToServer } from "./api/server-connection";
import { effectiveSettings, readSettings, serverAddress } from "./api/settings";
import { createTauriNotifications } from "./api/system-notifications";
import { ClockProvider } from "./app/clock-context";
import { FactoryProvider } from "./app/factory-context";
import { createPageDiagramRenderer, DiagramRendererContext } from "./app/mermaid-diagram-renderer";
import { createWaitingNotifier, type WaitingNotifier } from "./app/waiting-notifier";

/** Where the app is put together: which factory it talks to, on the
 * machine's clock, drawing diagrams with `mermaid`, and whether it
 * notifies. `VITE_FACTORY=fake` runs it on sample data in memory, with no
 * server and no notifications: for working on the screens. The check is
 * decided when building, so a normal build leaves the fake out. Otherwise
 * it talks to the server in the settings (changing it reloads the app),
 * and notifies in the desktop app's window only. */
if (import.meta.env.VITE_FACTORY === "fake") {
  void import("./api/demo-factory").then(({ createDemoFactory }) => start(createDemoFactory(), undefined));
} else {
  const server = connectToServer(serverAddress(effectiveSettings(readSettings())));
  start(server.factory, isTauri() ? createWaitingNotifier(server.events, server.factory, createTauriNotifications()) : undefined);
}

function start(factory: Factory, notifier: WaitingNotifier | undefined): void {
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <ClockProvider clock={systemClock}>
        <FactoryProvider factory={factory}>
          <DiagramRendererContext value={createPageDiagramRenderer()}>
            <App notifier={notifier} />
          </DiagramRendererContext>
        </FactoryProvider>
      </ClockProvider>
    </React.StrictMode>,
  );
}
