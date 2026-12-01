import { isTauri } from "@tauri-apps/api/core";
import { events, factory } from "../api/current-factory";
import { createTauriNotifications } from "../api/system-notifications";
import { createWaitingNotifier, type WaitingNotifier } from "./waiting-notifier";

/** The notifications of the desktop app. Null in a browser, where the
 * page asks for nothing and shows nothing, and on the fake. */
export const waitingNotifier: WaitingNotifier | null =
  events && isTauri() ? createWaitingNotifier(events, factory, createTauriNotifications()) : null;
