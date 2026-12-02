import {
  REFUSAL_CODES,
  Refusal,
  type AgentSession,
  type Answer,
  type Factory,
  type Finding,
  type GateCheck,
  type HistoryEntry,
  type Phase,
  type ProjectBoard,
  type Question,
  type RefusalCode,
  type SchedulerStatus,
  type Task,
  type TimelineEntry,
} from "./factory";
import type { ServerEvents } from "./server-events";

const API_ROOT = "/api/v1";
/** What stands in a route for a name that travels in the query instead. */
const ELSEWHERE = "-";
/** A session's log is named after when it started and its phase, with a
 * number when another session of the phase started in the same second. */
const LOG_NAME = /^(\d{4})(\d{2})(\d{2})T(\d{2})(\d{2})(\d{2})Z-(.+?)(?:-\d+)?\.jsonl$/;

type Fetch = typeof fetch;
type Query = Record<string, string>;

interface Route {
  path: string;
  query: Query;
}

/** The factory server at `address`, over its HTTP API. Each call is one
 * request, but `task`, which asks for each part of a task's detail. A
 * refusal is thrown as the server said it, with its code when the app
 * knows it. `onChange` listens to the server's events. */
export function createHttpFactory(address: string, send: Fetch, events: ServerEvents): Factory {
  const ask = async <T>(method: string, route: Route, body?: unknown): Promise<T> => {
    const response = await reach(address, send, method, route, body);
    if (!response.ok) {
      throw await refusal(response);
    }
    try {
      return (await response.json()) as T;
    } catch {
      throw new Error(`what answers at ${address} is not a factory server. Its address is in Settings.`);
    }
  };
  const get = <T>(route: Route) => ask<T>("GET", route);
  const act = async (project: string, slug: string, verb: string, body?: unknown): Promise<void> => {
    await ask("POST", ofTask(project, slug, `/${verb}`), body);
  };

  return {
    board: () => get<ProjectBoard[]>({ path: "/tasks", query: {} }),
    task: async (project, slug) => {
      const [task, questions, findings, history, plan, logs] = await Promise.all([
        get<Task>(ofTask(project, slug)),
        get<{ questions: Question[] }>(ofTask(project, slug, "/questions")),
        get<{ findings: Finding[] }>(ofTask(project, slug, "/findings")),
        get<HistoryEntry[]>(ofTask(project, slug, "/history")),
        get<{ files: { path: string; content: string }[] }>(ofTask(project, slug, "/plan")),
        get<{ logs: { name: string }[] }>(ofTask(project, slug, "/logs")),
      ]);
      return {
        task,
        questions: questions.questions,
        findings: findings.findings,
        history,
        plan_files: plan.files.map((file) => ({ path: file.path, markdown: file.content })),
        sessions: logs.logs.map((log) => session(log.name, task)),
      };
    },
    add: (project, description, slug) => ask<Task>("POST", ofProject(project, "/tasks"), { description, slug }),
    plan: (project, slug) => act(project, slug, "plan"),
    build: (project, slug) => act(project, slug, "build"),
    feedback: (project, slug, text) => act(project, slug, "feedback", { text }),
    answer: (project, slug, given) => act(project, slug, "answer", answerRequest(given)),
    close: (project, slug) => act(project, slug, "close"),
    cancel: (project, slug, discardWork) => act(project, slug, "cancel", { force: discardWork }),
    remove: async (project, slug) => {
      await ask("DELETE", ofTask(project, slug));
    },
    run: (project, slug) => act(project, slug, "run"),
    gate: async (project, slug) => (await get<{ checks: GateCheck[] }>(ofTask(project, slug, "/gate"))).checks,
    log: async (project, slug, name) => {
      const route = ofTask(project, slug, "/logs");
      return (await get<{ content: string }>({ ...route, query: { ...route.query, name } })).content;
    },
    timeline: async (project, slug) =>
      (await get<{ entries: TimelineEntry[] }>(ofTask(project, slug, "/timeline"))).entries,
    scheduler: () => get<SchedulerStatus>({ path: "/scheduler", query: {} }),
    onChange: (onChange) => events.subscribe({ onEvent: onChange, onConnect: onChange }),
  };
}

async function reach(address: string, send: Fetch, method: string, route: Route, body: unknown): Promise<Response> {
  const query = new URLSearchParams(route.query).toString();
  const url = `${address}${API_ROOT}${route.path}${query === "" ? "" : `?${query}`}`;
  try {
    return await send(url, {
      method,
      headers: body === undefined ? undefined : { "content-type": "application/json" },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch {
    throw new Error(`the factory server at ${address} does not answer. Is \`factory serve\` running there? Its address is in Settings.`);
  }
}

/** What the server refused: `{ error, code }`. Whatever else answers in
 * the server's place (a proxy, another program on its port) is told apart. */
async function refusal(response: Response): Promise<Error> {
  const body: unknown = await response.json().catch(() => null);
  const said = typeof body === "object" && body !== null ? (body as Record<string, unknown>) : {};
  if (typeof said.error !== "string") {
    return new Error(`the factory server answered ${response.status} without saying why`);
  }
  return new Refusal(said.error, known(said.code));
}

function known(code: unknown): RefusalCode | null {
  return REFUSAL_CODES.find((candidate) => candidate === code) ?? null;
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

/** What a log's name says about its session. The server keeps no outcome
 * per session: the task's history has what each phase ended with. */
function session(log: string, task: Task): AgentSession {
  const named = LOG_NAME.exec(log);
  if (!named) {
    return { at: task.updated_at, phase: task.phase, log, ended: null, seconds: null, outcome: null };
  }
  const [, year, month, day, hour, minute, second, phase] = named;
  return { at: `${year}-${month}-${day}T${hour}:${minute}:${second}Z`, phase: phase as Phase, log, ended: null, seconds: null, outcome: null };
}
