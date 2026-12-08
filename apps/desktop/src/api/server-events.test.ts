import { afterEach, beforeEach, expect, it, onTestFinished, vi } from "vitest";
import { SILENT_FOR_MS, createServerEvents, type EventStream, type ServerEvent, type Wakes } from "./server-events";
import type { z } from "zod";
import type { WireServerEvent } from "./wire/server-event";

const SERVER = "http://lab:7777";
const OPEN = 1;
const CLOSED = 2;

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

it("should open no stream until somebody listens", () => {
  const browser = fakeBrowser();

  createServerEvents(SERVER, browser.open);

  expect(browser.streams).toEqual([]);
});

it("should open the server's event stream for the first listener", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);

  events.subscribe(listener([]));

  expect(browser.streams.map((stream) => stream.url)).toEqual(["http://lab:7777/api/v1/events"]);
});

it("should share one stream between listeners", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  const first: ServerEvent[] = [];
  const second: ServerEvent[] = [];

  events.subscribe(listener(first));
  events.subscribe(listener(second));
  browser.streams[0]?.send({ project: "todo-cli", task: "add-tags", kind: "changed" });

  expect(browser.streams.length).toEqual(1);
  expect([first, second]).toEqual([
    [{ project: "todo-cli", task: "add-tags", kind: "changed" }],
    [{ project: "todo-cli", task: "add-tags", kind: "changed" }],
  ]);
});

it("should ignore a message that is not an event", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  const heard: ServerEvent[] = [];
  events.subscribe(listener(heard));

  browser.streams[0]?.sendRaw("not json");
  browser.streams[0]?.sendRaw(JSON.stringify({ project: "todo-cli" }));
  browser.streams[0]?.send({ project: "todo-cli", task: null, kind: "changed" });

  expect(heard).toEqual([{ project: "todo-cli", kind: "changed" }]);
});

it("should ignore an event whose fields are not what the server sends", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  const heard: ServerEvent[] = [];
  events.subscribe(listener(heard));

  browser.streams[0]?.sendRaw(JSON.stringify({ project: "todo-cli", task: 7, kind: "changed" }));
  browser.streams[0]?.sendRaw(JSON.stringify({ project: "todo-cli", task: "add-tags", kind: 1 }));
  browser.streams[0]?.send({ project: "todo-cli", task: "add-tags", kind: "agent-started" });

  expect(heard).toEqual([{ project: "todo-cli", task: "add-tags", kind: "agent-started" }]);
});

it("should hear an event of a kind it does not know as a change", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  const heard: ServerEvent[] = [];
  events.subscribe(listener(heard));

  browser.streams[0]?.send({ project: "todo-cli", task: "add-tags", kind: "agent-paused" });

  expect(heard).toEqual([{ project: "todo-cli", task: "add-tags", kind: "changed" }]);
});

it("should tell the listeners each time the stream connects", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  let connected = 0;
  events.subscribe({ onEvent: () => undefined, onConnect: () => (connected += 1) });

  browser.streams[0]?.connect();
  browser.streams[0]?.connect();

  expect(connected).toEqual(2);
});

it("should stop telling a listener that stopped listening", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  const gone: ServerEvent[] = [];
  const staying: ServerEvent[] = [];
  const stop = events.subscribe(listener(gone));
  events.subscribe(listener(staying));

  stop();
  browser.streams[0]?.send({ project: "todo-cli", task: "add-tags", kind: "agent-started" });

  expect([gone, staying, browser.streams[0]?.closed]).toEqual([
    [],
    [{ project: "todo-cli", task: "add-tags", kind: "agent-started" }],
    false,
  ]);
});

it("should close the stream when the last listener stops", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  const stop = events.subscribe(listener([]));

  stop();

  expect(browser.streams.map((stream) => stream.closed)).toEqual([true]);
});

it("should open a new stream for a listener after the last one stopped", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);

  events.subscribe(listener([]))();
  events.subscribe(listener([]));

  expect(browser.streams.map((stream) => stream.closed)).toEqual([true, false]);
});

it("should leave reconnecting to the browser if the connection drops", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  events.subscribe(listener([]));

  browser.streams[0]?.fail(OPEN);
  vi.advanceTimersByTime(10_000);

  expect(browser.streams.length).toEqual(1);
});

it("should open the stream again if the browser gave up on it", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  const heard: ServerEvent[] = [];
  events.subscribe(listener(heard));

  browser.streams[0]?.fail(CLOSED);
  vi.advanceTimersByTime(4999);
  const before = browser.streams.length;
  vi.advanceTimersByTime(1);
  browser.streams[1]?.send({ project: "yarrtube", task: "log-rotation", kind: "waits-on-human" });

  expect([before, browser.streams.length]).toEqual([1, 2]);
  expect(heard).toEqual([{ project: "yarrtube", task: "log-rotation", kind: "waits-on-human" }]);
});

it("should not open the stream again if nobody listens any more", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  const stop = events.subscribe(listener([]));

  browser.streams[0]?.fail(CLOSED);
  stop();
  vi.advanceTimersByTime(10_000);

  expect(browser.streams.length).toEqual(1);
});

it("should ignore a failure of a stream it closed", () => {
  const browser = fakeBrowser();
  const events = createServerEvents(SERVER, browser.open);
  events.subscribe(listener([]))();
  events.subscribe(listener([]));

  browser.streams[0]?.fail(CLOSED);
  vi.advanceTimersByTime(10_000);

  expect(browser.streams.length).toEqual(2);
});

it("should open a new stream if the stream hears nothing for 30 seconds", () => {
  const browser = fakeBrowser();
  let connected = 0;
  createServerEvents(SERVER, browser.open, fakeWakes().wakes).subscribe({
    onEvent: () => undefined,
    onConnect: () => (connected += 1),
  });

  vi.advanceTimersByTime(SILENT_FOR_MS - 1);
  const before = browser.streams.length;
  vi.advanceTimersByTime(1);
  browser.streams[1]?.connect();

  expect([before, browser.streams.map((stream) => stream.closed), connected]).toEqual([1, [true, false], 1]);
});

it("should keep a stream that hears keep-alives", () => {
  const browser = fakeBrowser();
  createServerEvents(SERVER, browser.open, fakeWakes().wakes).subscribe(listener([]));

  for (let at = 0; at < 90; at += 15) {
    vi.advanceTimersByTime(15_000);
    browser.streams[0]?.keepAlive();
  }

  expect(browser.streams.length).toEqual(1);
});

it("should keep a stream that hears events", () => {
  const browser = fakeBrowser();
  createServerEvents(SERVER, browser.open, fakeWakes().wakes).subscribe(listener([]));

  for (let at = 0; at < 90; at += 20) {
    vi.advanceTimersByTime(20_000);
    browser.streams[0]?.send({ project: "todo-cli", task: null, kind: "changed" });
  }

  expect(browser.streams.length).toEqual(1);
});

it("should open a new stream when the machine wakes", () => {
  const browser = fakeBrowser();
  const sleep = fakeWakes();
  let connected = 0;
  createServerEvents(SERVER, browser.open, sleep.wakes).subscribe({
    onEvent: () => undefined,
    onConnect: () => (connected += 1),
  });

  sleep.wake();
  browser.streams[1]?.connect();

  expect([browser.streams.map((stream) => stream.closed), connected]).toEqual([[true, false], 1]);
});

it("should open a stream waiting to be opened again only once on a wake", () => {
  const browser = fakeBrowser();
  const sleep = fakeWakes();
  createServerEvents(SERVER, browser.open, sleep.wakes).subscribe(listener([]));

  browser.streams[0]?.fail(CLOSED);
  sleep.wake();
  const before = browser.streams.length;
  vi.advanceTimersByTime(5000);

  expect([before, browser.streams.length]).toEqual([2, 2]);
});

it("should stop listening for wakes when nobody listens", () => {
  const browser = fakeBrowser();
  const sleep = fakeWakes();
  const events = createServerEvents(SERVER, browser.open, sleep.wakes);

  const stop = events.subscribe(listener([]));
  const whileListening = sleep.handlers();
  stop();
  sleep.wake();

  expect([whileListening, sleep.handlers(), browser.streams.length]).toEqual([1, 0, 1]);
});

it("should not open a silent stream again when nobody listens", () => {
  const browser = fakeBrowser();
  const stop = createServerEvents(SERVER, browser.open, fakeWakes().wakes).subscribe(listener([]));

  stop();
  vi.advanceTimersByTime(SILENT_FOR_MS * 2);

  expect(browser.streams.map((stream) => stream.closed)).toEqual([true]);
});

it("should hear wakes when the page becomes visible or goes online", () => {
  const browser = fakeBrowser();
  const stop = createServerEvents(SERVER, browser.open).subscribe(listener([]));

  pageVisible();
  document.dispatchEvent(new Event("visibilitychange"));
  const afterVisible = browser.streams.length;
  window.dispatchEvent(new Event("online"));
  const afterOnline = browser.streams.length;
  stop();
  window.dispatchEvent(new Event("online"));

  expect([afterVisible, afterOnline, browser.streams.length]).toEqual([2, 3, 3]);
});

/** The page reads as visible (jsdom's is hidden) until the test ends. */
function pageVisible(): void {
  Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "visible" });
  onTestFinished(() => {
    delete (document as { visibilityState?: unknown }).visibilityState;
  });
}

interface FakeStream extends EventStream {
  url: string;
  closed: boolean;
  readyState: number;
  send: (event: z.input<typeof WireServerEvent>) => void;
  keepAlive: () => void;
  sendRaw: (data: string) => void;
  connect: () => void;
  fail: (readyState: number) => void;
}

/** The browser's `EventSource`, as a list of the streams it opened, each
 * driven by the test. */
function fakeBrowser(): { streams: FakeStream[]; open: (url: string) => EventStream } {
  const streams: FakeStream[] = [];
  return {
    streams,
    open: (url) => {
      const keepAlives: (() => void)[] = [];
      const stream: FakeStream = {
        url,
        closed: false,
        readyState: 0,
        onmessage: null,
        onopen: null,
        onerror: null,
        addEventListener: (_type, listener) => keepAlives.push(listener),
        close: () => {
          stream.closed = true;
          stream.readyState = CLOSED;
        },
        send: (event) => stream.onmessage?.({ data: JSON.stringify(event) }),
        keepAlive: () => keepAlives.forEach((listener) => listener()),
        sendRaw: (data) => stream.onmessage?.({ data }),
        connect: () => {
          stream.readyState = OPEN;
          stream.onopen?.();
        },
        fail: (readyState) => {
          stream.readyState = readyState;
          stream.onerror?.();
        },
      };
      streams.push(stream);
      return stream;
    },
  };
}

/** The wake source of a test: `wake()` calls the handler it was given, if any. */
function fakeWakes(): { wakes: Wakes; wake: () => void; handlers: () => number } {
  const handlers = new Set<() => void>();
  return {
    wakes: (onWake) => {
      handlers.add(onWake);
      return () => handlers.delete(onWake);
    },
    wake: () => handlers.forEach((handler) => handler()),
    handlers: () => handlers.size,
  };
}

function listener(heard: ServerEvent[]) {
  return { onEvent: (event: ServerEvent) => heard.push(event) };
}
