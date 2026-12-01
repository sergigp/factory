import type { Factory } from "./factory";
import { createFakeFactory } from "./fake-factory";
import { createHttpFactory } from "./http-factory";
import { createServerEvents, type ServerEvents } from "./server-events";
import { readSettings, serverAddress } from "./settings";

/** `VITE_FACTORY=fake` runs the app on sample data in memory, with no
 * server: for working on the screens, and for the tests. */
const fake = import.meta.env.VITE_FACTORY === "fake";

/** The server the app talks to. Changing it in the settings reloads the app. */
export const address: string = serverAddress(readSettings());

/** What the server says happened, for what is not a screen (notifications).
 * Null on the fake, which has no server. */
export const events: ServerEvents | null = fake ? null : createServerEvents(address);

/** The factory the whole app talks to: the server, or the fake. */
export const factory: Factory = events
  ? createHttpFactory(address, (input, init) => fetch(input, init), events)
  : createFakeFactory();
