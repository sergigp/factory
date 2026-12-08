import type { Factory } from "./factory";
import { createHttpFactory } from "./http-factory";
import { createServerEvents, type ServerEvents } from "./server-events";

/** The factory server the app talks to, and what it says happened, for
 * what is not a screen (notifications). */
export interface ServerConnection {
  factory: Factory;
  events: ServerEvents;
}

/** The server at `address`: one event stream, shared by the factory's
 * `onChange` and whoever else listens. */
export function connectToServer(
  address: string,
  send: typeof fetch = (input, init) => fetch(input, init),
): ServerConnection {
  const events = createServerEvents(address);
  return { factory: createHttpFactory(address, send, events), events };
}
