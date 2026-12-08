import {
  type Attachment,
  REFUSAL_CODES,
  Refusal,
  type ActivityEntry,
  type AgentSession,
  type Archive,
  type ArchiveStats,
  type Answer,
  type Comment,
  type Factory,
  type Finding,
  type GateCheck,
  type HistoryEntry,
  type ProjectBoard,
  type Question,
  type RefusalCode,
  type SchedulerStatus,
  type Task,
  type TimelineEntry,
} from "./factory";
import type { ServerEvents } from "./server-events";
import type { WireArchive, WireArchiveStats } from "./wire/archive";
import type { WireFinding } from "./wire/finding";
import type { WireQuestion } from "./wire/question";
import type { WireSchedulerStatus } from "./wire/scheduler";
import type { WireProjectBoard, WireTask } from "./wire/task";
import type { WireActivityEntry, WireHistoryEntry, WireTimelineEntry } from "./wire/timeline";
import { withoutNulls } from "./without-nulls";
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
  const ask = async <T>(method: string, route: Route, body?: unknown, signal?: AbortSignal): Promise<T> => {
    const response = await reach(address, send, method, route, body, signal);
    if (!response.ok) {
      throw await refusal(response);
    }
    try {
      return (await response.json()) as T;
    } catch {
      throw new Error(`what answers at ${address} is not a factory server. Its address is in Settings.`);
    }
  };
  const get = <T>(route: Route) =>
    withinDeadline(address, (signal) => ask<T>("GET", route, undefined, signal));
  const act = async (project: string, slug: string, verb: string, body?: unknown): Promise<void> => {
    await ask("POST", ofTask(project, slug, `/${verb}`), body);
  };
  const readLog = async (project: string, slug: string, name: string): Promise<string> => {
    const route = ofTask(project, slug, "/logs");
    return (await get<{ content: string }>({ ...route, query: { ...route.query, name } })).content;
  };

  return {
    board: async () => {
      const board: ProjectBoard[] = withoutNulls(await get<WireProjectBoard[]>({ path: "/tasks", query: {} }));
      return board;
    },
    task: async (project, slug) => {
      const [wireTask, wireQuestions, wireFindings, wireHistory, plan, wireTimeline] = await Promise.all([
        get<WireTask>(ofTask(project, slug)),
        get<{ questions: WireQuestion[] }>(ofTask(project, slug, "/questions")),
        get<{ findings: WireFinding[] }>(ofTask(project, slug, "/findings")),
        get<WireHistoryEntry[]>(ofTask(project, slug, "/history")),
        get<{ files: { path: string; content: string }[] }>(ofTask(project, slug, "/plan")),
        get<{ entries: WireTimelineEntry[] }>(ofTask(project, slug, "/timeline")),
      ]);
      const task: Task = withoutNulls(wireTask);
      const questions: Question[] = withoutNulls(wireQuestions.questions);
      const findings: Finding[] = withoutNulls(wireFindings.findings);
      const history: HistoryEntry[] = withoutNulls(wireHistory);
      const timeline: TimelineEntry[] = withoutNulls(wireTimeline.entries);
      return {
        task,
        questions,
        findings,
        history,
        plan_files: plan.files.map((file) => ({ path: file.path, markdown: file.content })),
        sessions: timeline.flatMap(sessionOf),
        attachments: task.attachments ?? [],
      };
    },
    add: async (project, description, slug) => {
      const task: Task = withoutNulls(await ask<WireTask>("POST", ofProject(project, "/tasks"), { description, slug: slug ?? null }));
      return task;
    },
    edit: (project, slug, description) => act(project, slug, "edit", { description }),
    plan: (project, slug) => act(project, slug, "plan"),
    build: (project, slug) => act(project, slug, "build"),
    feedback: (project, slug, text) => act(project, slug, "feedback", { text }),
    answer: (project, slug, given) => act(project, slug, "answer", answerRequest(given)),
    close: (project, slug) => act(project, slug, "close"),
    cancel: (project, slug, discardWork) => act(project, slug, "cancel", { force: discardWork }),
    remove: async (project, slug) => {
      await ask("DELETE", ofTask(project, slug));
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
      return (await response.json()) as Attachment;
    },
    detach: async (project, slug, name) => {
      await ask("DELETE", ofTask(project, slug, `/attachments/${encodeURIComponent(name)}`));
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
    gate: async (project, slug) => (await get<{ checks: GateCheck[] }>(ofTask(project, slug, "/gate"))).checks,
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
      const entries: ActivityEntry[] = withoutNulls((await get<{ entries: WireActivityEntry[] }>({ ...route, query })).entries);
      return entries;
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
      const archive: Archive = withoutNulls(await get<WireArchive>({ ...route, query }));
      return archive;
    },
    archiveStats: async (project) => {
      const stats: ArchiveStats = withoutNulls(await get<WireArchiveStats>(ofProject(project, "/archive/stats")));
      return stats;
    },
    timeline: async (project, slug) => {
      const entries: TimelineEntry[] = withoutNulls((await get<{ entries: WireTimelineEntry[] }>(ofTask(project, slug, "/timeline"))).entries);
      return entries;
    },
    scheduler: async () => {
      const status: SchedulerStatus = withoutNulls(await get<WireSchedulerStatus>({ path: "/scheduler", query: {} }));
      return status;
    },
    moveInQueue: async (project, task, position) => {
      await ask("POST", { path: "/scheduler/queue/move", query: {} }, { project, task, position });
    },
    comments: async (project, slug) =>
      (await get<{ slug: string; waiting: number; comments: Comment[] }>(ofTask(project, slug, "/comments"))).comments,
    setRoute: async (project, slug, route) => {
      const task: Task = withoutNulls(await ask<WireTask>("POST", ofTask(project, slug, "/route"), { route }));
      return task;
    },
    approve: async (project, slug) => {
      const task: Task = withoutNulls(await ask<WireTask>("POST", ofTask(project, slug, "/approve")));
      return task;
    },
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
  const body: unknown = await response.json().catch(() => undefined);
  const said = typeof body === "object" && body !== null ? (body as Record<string, unknown>) : {};
  if (typeof said.error !== "string") {
    return new Error(`the factory server answered ${response.status} without saying why`);
  }
  return new Refusal(said.error, known(said.code));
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
