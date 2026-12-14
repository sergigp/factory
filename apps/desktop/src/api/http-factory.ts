import type { z } from "zod";
import {
  REFUSAL_CODES,
  Refusal,
  type AgentSession,
  type Answer,
  type Factory,
  type RefusalCode,
  type TimelineEntry,
} from "./factory";
import type { ServerEvents } from "./server-events";
import { WireActivity } from "./wire/activity-entry";
import { WireArchive } from "./wire/archive";
import { WireArchiveStats } from "./wire/archive-stats";
import { WireAttachment } from "./wire/attachment";
import { WireCommentList } from "./wire/comment";
import { WireFindingList } from "./wire/finding";
import { WireGate } from "./wire/gate-check";
import { WireHistory } from "./wire/history-entry";
import { WireLog } from "./wire/log";
import { WirePlan } from "./wire/plan";
import { WireBoard } from "./wire/project-board";
import { WireQuestionList } from "./wire/question";
import { WireRefusal } from "./wire/refusal";
import { WireSchedulerStatus } from "./wire/scheduler-status";
import { WireTask } from "./wire/task";
import { WireTimeline } from "./wire/timeline-entry";
import { messageOf } from "../shared/error-message";

const API_ROOT = "/api/v1";
/** What stands in a route for a name that travels in the query instead. */
const ELSEWHERE = "-";

/** How long a read may take, its body included. */
export const READ_DEADLINE_MS = 20_000;

type Fetch = typeof fetch;
type Query = Record<string, string>;

interface Route {
  path: string;
  query: Query;
}

/** The part of the browser's `EventSource` following a log uses. */
export interface LogStream {
  onmessage: ((message: { data: string }) => void) | null;
  onerror: (() => void) | null;
  addEventListener(type: "end", listener: () => void): void;
  close(): void;
}

/** The factory server at `address`, over its HTTP API. Each call is one
 * request, but `task`, which asks for each part of a task's detail. A
 * refusal is thrown as the server said it, with its code when the app
 * knows it. `onChange` listens to the server's events. `openLog` opens
 * the stream of a followed log: an `EventSource`, unless a test speaks
 * through its own. */
export function createHttpFactory(
  address: string,
  send: Fetch,
  events: ServerEvents,
  openLog: (url: string) => LogStream = (url) => new EventSource(url) as LogStream,
): Factory {
  /** Sends a request and answers its body as JSON, or throws what the
   * server refused. */
  const answer = async (method: string, route: Route, body?: unknown, signal?: AbortSignal): Promise<unknown> => {
    const response = await reach(address, send, method, route, body, signal);
    if (!response.ok) {
      throw await refusal(response);
    }
    try {
      return await response.json();
    } catch {
      throw new Error(`what answers at ${address} is not a factory server. Its address is in Settings.`);
    }
  };
  /** A request whose answer is read with `schema`. */
  const ask = async <S extends z.ZodType>(method: string, route: Route, schema: S, body?: unknown, signal?: AbortSignal): Promise<z.output<S>> =>
    bodyOf(schema, await answer(method, route, body, signal), `${method} ${API_ROOT}${route.path}`);
  const get = <S extends z.ZodType>(route: Route, schema: S) =>
    withinDeadline(address, (signal) => ask("GET", route, schema, undefined, signal));
  const act = async (project: string, slug: string, verb: string, body?: unknown): Promise<void> => {
    await answer("POST", ofTask(project, slug, `/${verb}`), body);
  };
  const readLog = async (project: string, slug: string, name: string): Promise<string> => {
    const route = ofTask(project, slug, "/logs");
    return (await get({ ...route, query: { ...route.query, name } }, WireLog)).content;
  };

  return {
    board: () => get({ path: "/tasks", query: {} }, WireBoard),
    task: async (project, slug) => {
      const [task, { questions }, { findings }, history, plan, { entries }] = await Promise.all([
        get(ofTask(project, slug), WireTask),
        get(ofTask(project, slug, "/questions"), WireQuestionList),
        get(ofTask(project, slug, "/findings"), WireFindingList),
        get(ofTask(project, slug, "/history"), WireHistory),
        get(ofTask(project, slug, "/plan"), WirePlan),
        get(ofTask(project, slug, "/timeline"), WireTimeline),
      ]);
      return {
        task,
        questions,
        findings,
        history,
        plan_files: plan.files.map((file) => ({ path: file.path, markdown: file.content })),
        ...(plan.source && { plan_source: plan.source }),
        sessions: entries.flatMap(sessionOf),
        attachments: task.attachments ?? [],
      };
    },
    add: (project, description, slug, autoBuild) =>
      ask("POST", ofProject(project, "/tasks"), WireTask, { description, slug: slug ?? null, auto_build: autoBuild }),
    edit: (project, slug, description) => act(project, slug, "edit", { description }),
    plan: (project, slug) => act(project, slug, "plan"),
    build: (project, slug) => act(project, slug, "build"),
    feedback: (project, slug, text) => act(project, slug, "feedback", { text }),
    answer: (project, slug, given) => act(project, slug, "answer", answerRequest(given)),
    close: (project, slug) => act(project, slug, "close"),
    cancel: (project, slug, discardWork) => act(project, slug, "cancel", { force: discardWork }),
    remove: async (project, slug) => {
      await answer("DELETE", ofTask(project, slug));
    },
    attach: async (project, slug, image) => {
      const route = ofTask(project, slug, "/attachments");
      const response = await reachWith(address, send, { ...route, query: { ...route.query, name: image.name } }, {
        method: "POST",
        headers: { "content-type": image.type },
        body: image,
      });
      if (!response.ok) {
        throw await refusal(response);
      }
      return bodyOf(WireAttachment, await response.json(), `POST ${API_ROOT}${route.path}`);
    },
    detach: async (project, slug, name) => {
      await answer("DELETE", ofTask(project, slug, `/attachments/${encodeURIComponent(name)}`));
    },
    attachment: (project, slug, name) =>
      withinDeadline(address, async (signal) => {
        const response = await reachWith(address, send, ofTask(project, slug, `/attachments/${encodeURIComponent(name)}`), {
          method: "GET",
          signal,
        });
        if (!response.ok) {
          throw await refusal(response);
        }
        return response.blob();
      }),
    run: (project, slug) => act(project, slug, "run"),
    gate: async (project, slug) => (await get(ofTask(project, slug, "/gate"), WireGate)).checks,
    log: readLog,
    followLog: (project, slug, name, listener, tail) => {
      const route = ofTask(project, slug, "/logs");
      const query = { ...route.query, follow: "true", name, ...(tail === undefined ? {} : { tail: String(tail) }) };
      const stream = openLog(urlOf(address, { ...route, query }));
      let following = true;
      const stop = () => {
        following = false;
        stream.close();
      };
      stream.onmessage = (message) => listener.line(message.data);
      stream.addEventListener("end", () => {
        stop();
        listener.end();
      });
      // A stream says nothing of why it failed: the log read whole does.
      stream.onerror = () => {
        stop();
        readLog(project, slug, name).then(
          () => listener.fail(`the factory server at ${address} stopped sending the log`),
          (error: unknown) => listener.fail(messageOf(error)),
        );
      };
      return () => {
        if (following) {
          stop();
        }
      };
    },
    activity: async (project, page) => {
      const route = ofProject(project, "/activity");
      const query = {
        ...route.query,
        ...(page?.before === undefined ? {} : { before: page.before }),
        ...(page?.limit === undefined ? {} : { limit: String(page.limit) }),
      };
      const { entries, sent } = await get({ ...route, query }, WireActivity);
      const full = sent !== undefined && page?.limit !== undefined && sent.count >= page.limit;
      return { entries, earlierFrom: full ? (sent.oldestAt ?? entries.at(-1)?.entry.at) : undefined };
    },
    archive: async (project, page) => {
      const route = ofProject(project, "/archive");
      const query = {
        ...route.query,
        ...(page?.search === undefined ? {} : { search: page.search }),
        ...(page?.outcome === undefined ? {} : { outcome: page.outcome }),
        ...(page?.sort === undefined ? {} : { sort: page.sort }),
        ...(page?.offset === undefined ? {} : { offset: String(page.offset) }),
        ...(page?.limit === undefined ? {} : { limit: String(page.limit) }),
      };
      return get({ ...route, query }, WireArchive);
    },
    archiveStats: (project) => get(ofProject(project, "/archive/stats"), WireArchiveStats),
    timeline: async (project, slug) => (await get(ofTask(project, slug, "/timeline"), WireTimeline)).entries,
    scheduler: () => get({ path: "/scheduler", query: {} }, WireSchedulerStatus),
    moveInQueue: async (project, task, position) => {
      await answer("POST", { path: "/scheduler/queue/move", query: {} }, { project, task, position });
    },
    comments: async (project, slug) => (await get(ofTask(project, slug, "/comments"), WireCommentList)).comments,
    setRoute: (project, slug, route) => ask("POST", ofTask(project, slug, "/route"), WireTask, { route }),
    approve: (project, slug) => ask("POST", ofTask(project, slug, "/approve"), WireTask),
    onChange: (onChange) => events.subscribe({ onEvent: onChange, onConnect: onChange }),
  };
}

async function reach(
  address: string,
  send: Fetch,
  method: string,
  route: Route,
  body: unknown,
  signal: AbortSignal | undefined,
): Promise<Response> {
  return reachWith(address, send, route, {
    method,
    signal,
    headers: body === undefined ? undefined : { "content-type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
}

/** One request as it is given, or why the server could not be reached. */
async function reachWith(address: string, send: Fetch, route: Route, init: RequestInit): Promise<Response> {
  try {
    return await send(urlOf(address, route), init);
  } catch {
    throw new Error(`the factory server at ${address} does not answer. Is \`factory serve\` running there? Its address is in Settings.`);
  }
}

function urlOf(address: string, route: Route): string {
  const query = new URLSearchParams(route.query).toString();
  return `${address}${API_ROOT}${route.path}${query === "" ? "" : `?${query}`}`;
}

/** What the server refused: `{ error, code }`. Whatever else answers in
 * the server's place (a proxy, another program on its port) is told apart. */
async function refusal(response: Response): Promise<Error> {
  const said = WireRefusal.safeParse(await response.json().catch(() => undefined));
  if (!said.success) {
    return new Error(`the factory server answered ${response.status} without saying why`);
  }
  return new Refusal(said.data.error, known(said.data.code));
}

/** `body` read with `schema`, or an error that says which answer and
 * where in its body the app could not read it. */
function bodyOf<S extends z.ZodType>(schema: S, body: unknown, answering: string): z.output<S> {
  const read = schema.safeParse(body);
  if (read.success) {
    return read.data;
  }
  const where = read.error.issues.map((issue) => `${pathOf(issue.path)}: ${issue.message}`).join("; ");
  throw new Error(`the factory server answered ${answering} with a body the app cannot read (${where}). Is the app as recent as the server?`);
}

/** A path in a body as `tasks[0].phase`; the whole body as `the body`. */
function pathOf(path: readonly PropertyKey[]): string {
  const written = path.map((key) => (typeof key === "number" ? `[${key}]` : `.${String(key)}`)).join("").replace(/^\./, "");
  return written === "" ? "the body" : written;
}

function known(code: unknown): RefusalCode | undefined {
  return REFUSAL_CODES.find((candidate) => candidate === code);
}

function ofProject(project: string, rest = ""): Route {
  return fitsInPath(project)
    ? { path: `/projects/${project}${rest}`, query: {} }
    : { path: `/projects/${ELSEWHERE}${rest}`, query: { project } };
}

function ofTask(project: string, slug: string, rest = ""): Route {
  const tasks = ofProject(project, "/tasks");
  return fitsInPath(slug)
    ? { path: `${tasks.path}/${slug}${rest}`, query: tasks.query }
    : { path: `${tasks.path}/${ELSEWHERE}${rest}`, query: { ...tasks.query, task: slug } };
}

/** Whether a name can stand in a path as it is. The others travel in the
 * query, so the server gets what was typed and refuses it in its words. */
function fitsInPath(name: string): boolean {
  return /^[A-Za-z0-9._-]+$/.test(name) && ![".", "..", ELSEWHERE].includes(name);
}

function answerRequest(given: Answer) {
  return {
    answers: Object.entries(given.questions).map(([question, answer]) => ({ question, answer })),
    decisions: Object.entries(given.findings).map(([finding, decision]) => ({ finding, decision })),
    comment: given.comment.trim() === "" ? null : given.comment,
  };
}

/** A session of the timeline, as the app shows it. */
function sessionOf(entry: TimelineEntry): AgentSession[] {
  if (entry.kind !== "session") {
    return [];
  }
  const { at, phase, log, ended, seconds, outcome, usage } = entry;
  return [{ at, phase, log, ended, seconds, outcome, usage }];
}

/** Runs `read` with a signal aborted after `READ_DEADLINE_MS`; whatever
 * it fails with once aborted becomes "the factory server at <address>
 * did not answer in 20 seconds". */
async function withinDeadline<T>(address: string, read: (signal: AbortSignal) => Promise<T>): Promise<T> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), READ_DEADLINE_MS);
  try {
    return await read(controller.signal);
  } catch (error) {
    throw controller.signal.aborted ? silence(address) : error;
  } finally {
    clearTimeout(timer);
  }
}

function silence(address: string): Error {
  return new Error(`the factory server at ${address} did not answer in ${READ_DEADLINE_MS / 1000} seconds`);
}
