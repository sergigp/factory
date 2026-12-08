import { WireServerEvent } from "./wire/server-event";

/** What the server says happened, as it happens. */
export interface ServerEvent {
  project: string;
  /** Absent for what is about a project and no task of it. */
  task?: string;
  kind: "changed" | "waits-on-human" | "agent-started" | "agent-finished" | "run-failed";
}

/** The part of the browser's `EventSource` the app uses. */
export interface EventStream {
  onmessage: ((message: { data: string }) => void) | null;
  onopen: (() => void) | null;
  onerror: (() => void) | null;
  readonly readyState: number;
  addEventListener(type: "keep-alive", listener: () => void): void;
  close(): void;
}

/** Calls `onWake` each time the machine may have slept or lost the
 * network. Returns how to stop. */
export type Wakes = (onWake: () => void) => () => void;

/** How long a stream may hear nothing before it is taken for dead. */
export const SILENT_FOR_MS = 30_000;

export interface EventListener {
  onEvent(event: ServerEvent): void;
  /** The stream is connected, for the first time or again. Whatever
   * happened before that was not heard: ask the server for the state. */
  onConnect?(): void;
}

/** The server's event stream, shared by whoever listens. */
export interface ServerEvents {
  /** Listens from now on. Returns how to stop. */
  subscribe(listener: EventListener): () => void;
}

const CLOSED = 2;
/** How long until a stream the browser gave up on is opened again. */
const RETRY_MS = 5000;

/** The events of the server at `address`: one connection, open while
 * somebody listens. The browser reconnects by itself when the connection
 * drops; a stream it gave up on (the server refused it) is opened again. */
export function createServerEvents(
  address: string,
  open: (url: string) => EventStream = (url) => new EventSource(url) as EventStream,
  wakes: Wakes = browserWakes,
): ServerEvents {
  const listeners = new Set<EventListener>();
  let stream: EventStream | undefined;
  let retry: ReturnType<typeof setTimeout> | undefined;
  let watchdog: ReturnType<typeof setTimeout> | undefined;
  let stopWakes: (() => void) | undefined;

  const clearTimers = () => {
    if (retry !== undefined) {
      clearTimeout(retry);
      retry = undefined;
    }
    if (watchdog !== undefined) {
      clearTimeout(watchdog);
      watchdog = undefined;
    }
  };

  /** Hears something: the stream is alive for another `SILENT_FOR_MS`. */
  const heard = () => {
    if (watchdog !== undefined) {
      clearTimeout(watchdog);
    }
    watchdog = setTimeout(replace, SILENT_FOR_MS);
  };

  const connect = () => {
    const opened = open(`${address}/api/v1/events`);
    stream = opened;
    heard();
    opened.onopen = () => {
      heard();
      listeners.forEach((listener) => listener.onConnect?.());
    };
    opened.onmessage = (message) => {
      heard();
      const event = parse(message.data);
      if (event) {
        listeners.forEach((listener) => listener.onEvent(event));
      }
    };
    opened.addEventListener("keep-alive", heard);
    opened.onerror = () => {
      if (opened.readyState === CLOSED && stream === opened) {
        retry = setTimeout(connect, RETRY_MS);
      }
    };
  };

  /** Closes the stream, whatever its state, and opens a new one. */
  const replace = () => {
    clearTimers();
    stream?.close();
    connect();
  };

  const disconnect = () => {
    clearTimers();
    stopWakes?.();
    stopWakes = undefined;
    stream?.close();
    stream = undefined;
  };

  return {
    subscribe: (listener) => {
      listeners.add(listener);
      if (stream === undefined) {
        connect();
        stopWakes = wakes(replace);
      }
      return () => {
        listeners.delete(listener);
        if (listeners.size === 0) {
          disconnect();
        }
      };
    },
  };
}

/** The event a message says; none for a message that is not one, which
 * a listener could do nothing with. */
function parse(data: string): ServerEvent | undefined {
  try {
    const read = WireServerEvent.safeParse(JSON.parse(data));
    return read.success ? read.data : undefined;
  } catch {
    return undefined;
  }
}

/** `visibilitychange` to visible on `document`, `online` on `window`. */
function browserWakes(onWake: () => void): () => void {
  const onVisibility = () => {
    if (document.visibilityState === "visible") {
      onWake();
    }
  };
  document.addEventListener("visibilitychange", onVisibility);
  window.addEventListener("online", onWake);
  return () => {
    document.removeEventListener("visibilitychange", onVisibility);
    window.removeEventListener("online", onWake);
  };
}
