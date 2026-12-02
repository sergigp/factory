import type { Factory } from "./factory";
import { createFakeFactory, type FakeFactory } from "./fake-factory";
import { createHttpFactory } from "./http-factory";
import { createServerEvents, type ServerEvents } from "./server-events";
import { effectiveSettings, readSettings, serverAddress } from "./settings";

interface CurrentFactory {
  /** The factory the whole app talks to: the server, or the fake. */
  factory: Factory;
  /** What the server says happened, for what is not a screen
   * (notifications). Null on the fake, which has no server. */
  events: ServerEvents | null;
  /** The fake, for the tests to reset it or make it refuse. Null on the
   * server. */
  fakeFactory: FakeFactory | null;
}

/** The server the app talks to. Changing it in the settings reloads the app.
 * A page the server serves always talks to that server. */
export const address: string = serverAddress(effectiveSettings(readSettings()));

export const { factory, events, fakeFactory }: CurrentFactory = pickFactory(
  import.meta.env.VITE_FACTORY,
  address,
);

/** `fake` runs the app on sample data in memory, with no server: for
 * working on the screens, and for the tests. Anything else talks to the
 * server at `address`. */
export function pickFactory(
  kind: string | undefined,
  address: string,
): CurrentFactory {
  if (kind === "fake") {
    const fake = createFakeFactory();
    return { factory: fake, events: null, fakeFactory: fake };
  }
  const events = createServerEvents(address);
  return {
    factory: createHttpFactory(
      address,
      (input, init) => fetch(input, init),
      events,
    ),
    events,
    fakeFactory: null,
  };
}
