import { planFileName, taskListProgress } from "./plan-files";
import { messageOf } from "../shared/error-message";
import type { Clock } from "./clock";
import { type Attachment, type Comment, type Factory, type GateCheck, type LogListener, type PlanProgress, type ProjectBoard, type Readiness, Refusal, type SchedulerStatus, type Task } from "./factory";
import { WRITES, type FactoryCall, type Verb } from "./factory-call";
import type { FakeProject } from "./fake-project";
import * as fakeTask from "./fake-task";
import type { FakeTask } from "./fake-task";

/** The comment that approves a pull request, as the factory posts it. */
const APPROVE = "/approve";

/** How many agents the fake's scheduler starts at once. */
const MAX_AGENTS = 3;

/** How long the fake takes over what it does, in milliseconds. */
export interface FakeDelays {
  /** To answer a call, so loading states are seen. */
  answer: number;
  /** To run the checks of a gate. */
  checks: number;
  /** Between two lines of a log it sends. */
  line: number;
  /** For an agent to finish one phase; undefined: agents end only when
   * `finishAgent` says so. */
  agent: number | undefined;
  /** Until somebody merges a pull request a task opened; undefined: only
   * when `mergePullRequest` says so. Closing the task before that is
   * refused, as the real factory does. */
  merge: number | undefined;
  /** Until the factory's next check of a pull request sees an approval;
   * undefined: only when `checkPullRequest` says so. */
  check: number | undefined;
}

/** What the fake starts with. */
export interface FakeFactoryOptions {
  /** The board: nothing else is on it. */
  projects: readonly FakeProject[];
  clock: Clock;
  /** Answers at once, and agents and merges wait to be told, unless given. */
  delays?: Partial<FakeDelays>;
  /** Each of these verbs fails with its error, as a server that refuses it
   * (or cannot be reached) would, until `allow`. */
  failing?: Partial<Record<Verb, Error>>;
  /** What the scheduler says, whatever the tasks are; worked out from the
   * tasks unless given. */
  scheduler?: SchedulerStatus;
  /** The scheduler starts no agent, as a paused server's: a task that
   * waits on one waits in the queue, paused. */
  paused?: boolean;
}

/** The fake, with what only the tests need: a server that refuses or
 * holds its answers, what it was asked, and the server moving on by itself. */
export interface FakeFactory extends Factory {
  /** What the fake was asked, oldest first: every write when no verb is
   * given, or else every call of the verbs given, reads included. */
  calls<V extends Verb>(...verbs: V[]): readonly Extract<FactoryCall, { verb: V }>[];
  /** Every call of `verb` fails with `error` from now on, as a server that
   * refuses it (or cannot be reached) would. */
  refuse(verb: Verb, error: Error): void;
  /** Calls of `verb` go through again. */
  allow(verb: Verb): void;
  /** Calls of `verb` get no answer until `release`, as a slow server's. */
  hold(verb: Verb): void;
  /** The calls of `verb` held get their answer, as things stand now, and
   * the next ones are answered again: in the order they were asked, or
   * the newest first with `newest-first`, as a server whose answers to
   * an older call come late. */
  release(verb: Verb, order?: "as-asked" | "newest-first"): void;
  /** The agent at work on the task finishes its phase, as when its delay
   * passes; the next phase's agent starts if the task waits on one. */
  finishAgent(project: string, slug: string): void;
  /** Somebody merges the task's pull request on GitHub. */
  mergePullRequest(project: string, slug: string): void;
  /** The factory checks the task's pull request, as it does every minute:
   * an `/approve` posted on it while it waited for approval moves it on. */
  checkPullRequest(project: string, slug: string): void;
  /** The project reads as `readiness` from now on, as when its setup
   * changes on the server. */
  setReadiness(project: string, readiness: Readiness): void;
  /** The task carries `problem`, as when the scheduler could not start its
   * agent. */
  setProblem(project: string, slug: string, problem: string): void;
  /** The task carries `title`, as when the server's title agent made it. */
  setTitle(project: string, slug: string, title: string): void;
  /** The task carries `task`'s fields, as when the server moved it on by itself. */
  setTask(project: string, slug: string, task: Partial<Task>): void;
  /** The task's detail carries `detail`'s fields (plan files, sessions…),
   * and what only the fake keeps (the images' bytes…). */
  setDetail(project: string, slug: string, detail: Partial<Omit<FakeTask, "task">>): void;
  /** The task's pull request has `comments`, as the server reads them. */
  setComments(project: string, slug: string, comments: readonly Comment[]): void;
  /** The scheduler says `status` from now on, whatever the tasks are, as
   * when it queues or pauses tasks the fake would have started. */
  setScheduler(status: SchedulerStatus): void;
  /** The agent of a session at work writes `line` to its log. */
  writeLog(project: string, slug: string, name: string, line: string): void;
  /** Following the log `name` of the task fails with `message`, as when
   * the connection to the server drops. */
  breakLog(project: string, slug: string, name: string, message: string): void;
  /** How many follow the log `name` of the task now. */
  following(project: string, slug: string, name: string): number;
}

/** A factory in memory, on the board it is given, with agents that are
 * only timers. It stands in for the factory server in the tests, and in
 * demo mode while the screens are worked on. As the server does, it starts
 * the agent of a task whose next move became an agent's. */
export function createFakeFactory(options: FakeFactoryOptions): FakeFactory {
  const { clock } = options;
  const now = () => clock.now();
  const delays: FakeDelays = { answer: 0, checks: 0, line: 0, agent: undefined, merge: undefined, check: undefined, ...options.delays };
  let projects: FakeProject[] = [...options.projects];
  const refusals = new Map<Verb, Error>(Object.entries(options.failing ?? {}) as [Verb, Error][]);
  const readiness = new Map<string, Readiness>(
    projects.flatMap((project) => (project.readiness ? [[project.name, project.readiness] as const] : [])),
  );
  /** What the scheduler says when a test set it; else it is worked out from the tasks. */
  let scheduled: SchedulerStatus | undefined = options.scheduler;
  /** The queue as the last move left it, applied to what the scheduler says. */
  let queueOrder: TaskKey[] = [];
  const listeners = new Set<() => void>();
  /** What agents at work wrote to their logs since the board was seeded,
   * and who follows each log, by `logKey`. */
  const written = new Map<string, string[]>();
  const followers = new Map<string, Set<LogListener>>();
  /** The review comments of the tasks' pull requests, by `[project, slug]`. */
  const comments = new Map<string, readonly Comment[]>(
    projects.flatMap((project) => Object.entries(project.comments ?? {}).map(([slug, said]) => [commentsKey(project.name, slug), said] as const)),
  );
  const received: FactoryCall[] = [];
  const held = new Set<Verb>();
  /** The answers held back, in the order they were asked. */
  let waiting: { verb: Verb; answer: () => void }[] = [];

  const changed = () => listeners.forEach((listener) => listener());

  const exists = (project: string, slug: string): boolean =>
    projects.some((candidate) => candidate.name === project && candidate.tasks.some((task) => task.task.slug === slug));

  const find = (project: string, slug: string): FakeTask => {
    const found = projects.find((candidate) => candidate.name === project)?.tasks.find((task) => task.task.slug === slug);
    if (!found) {
      throw new Refusal(`task '${slug}' not found`);
    }
    return found;
  };

  const replaceTasks = (project: string, tasks: (current: FakeTask[]) => FakeTask[]) => {
    projects = projects.map((candidate) =>
      candidate.name === project ? { ...candidate, tasks: tasks(candidate.tasks) } : candidate,
    );
    endFinishedLogs();
    changed();
  };

  /** The followers of a log whose session is no longer at work hear its end. */
  const endFinishedLogs = () => {
    [...followers].forEach(([key, following]) => {
      const [project, slug, name] = JSON.parse(key) as [string, string, string];
      if (!exists(project, slug) || !fakeTask.atWork(find(project, slug), name)) {
        followers.delete(key);
        following.forEach((listener) => listener.end());
      }
    });
  };

  const change = (project: string, slug: string, transition: (task: FakeTask) => FakeTask) => {
    const next = transition(find(project, slug));
    replaceTasks(project, (tasks) => tasks.map((task) => (task.task.slug === slug ? next : task)));
  };

  /** Logs `call`, then answers it with `work` after `after`, unless its
   * verb is refused (it fails) or held (it waits for `release`). */
  const answerLater = <T>(call: FactoryCall, work: () => T, after = delays.answer): Promise<T> => {
    received.push(call);
    return new Promise((resolve, reject) => {
      const answer = () => {
        try {
          const refusal = refusals.get(call.verb);
          if (refusal) {
            throw refusal;
          }
          resolve(work());
        } catch (error) {
          reject(error instanceof Error ? error : new Error(String(error)));
        }
      };
      setTimeout(() => (held.has(call.verb) ? waiting.push({ verb: call.verb, answer }) : answer()), after);
    });
  };

  /** The agent at work on the task ends its phase after the agent delay,
   * unless it ended before. */
  const drive = (project: string, slug: string) => {
    if (delays.agent === undefined) {
      return;
    }
    const session = fakeTask.currentLogOf(find(project, slug));
    setTimeout(() => {
      if (exists(project, slug) && find(project, slug).task.agent_running && fakeTask.currentLogOf(find(project, slug)) === session) {
        finishAgent(project, slug);
      }
    }, delays.agent);
  };

  /** One agent per phase, for as long as the next move is an agent's. */
  const finishAgent = (project: string, slug: string) => {
    if (!find(project, slug).task.agent_running) {
      throw new Error(`no agent is at work on '${slug}' of '${project}'`);
    }
    change(project, slug, (current) => fakeTask.endAgent(current, now()));
    const after = find(project, slug).task;
    if (after.waits_on === "agent") {
      change(project, slug, (current) => fakeTask.startAgent(current, now()));
      drive(project, slug);
    }
    if (after.phase === "review" && delays.merge !== undefined) {
      setTimeout(() => exists(project, slug) && change(project, slug, fakeTask.mergePullRequest), delays.merge);
    }
  };

  const checkPullRequest = (project: string, slug: string) => {
    const { task } = find(project, slug);
    const approved = (comments.get(commentsKey(project, slug)) ?? []).some((comment) => comment.body.trim() === APPROVE);
    if (task.phase === "review" && task.waiting_for === "approval" && approved) {
      change(project, slug, (current) => fakeTask.approve(current, now()));
    }
  };

  /** A human's move, then what the server's scheduler does after it. */
  const move = (project: string, slug: string, transition: (task: FakeTask) => FakeTask) => {
    change(project, slug, transition);
    const after = find(project, slug).task;
    if (after.waits_on === "agent" && !after.agent_running && options.paused !== true) {
      change(project, slug, (current) => fakeTask.startAgent(current, now()));
      drive(project, slug);
    }
  };

  /** What the scheduler says: as a test set it, or worked out from the tasks, with the
   * tasks a move placed first, in their order. */
  const schedulerStatus = (): SchedulerStatus => {
    const status = scheduled ?? workedOutScheduler();
    const place = (entry: TaskKey) => queueOrder.findIndex((placed) => sameTask(placed, entry));
    const placed = status.queue.filter((entry) => place(entry) >= 0).sort((a, b) => place(a) - place(b));
    return { ...status, queue: [...placed, ...status.queue.filter((entry) => place(entry) < 0)] };
  };

  const workedOutScheduler = (): SchedulerStatus => {
    const tasks = projects.flatMap((project) => project.tasks.map((fake) => ({ project: project.name, fake })));
    return {
      max_agents: MAX_AGENTS,
      running: tasks
        .filter(({ fake }) => fake.task.agent_running)
        .map(({ project, fake }) => ({ project, task: fake.task.slug, log: fakeTask.currentLogOf(fake) })),
      queue: tasks
        .filter(({ fake }) => fake.task.waits_on === "agent" && !fake.task.agent_running)
        .map(({ project, fake }) => ({
          project,
          task: fake.task.slug,
          waiting_since: fake.task.updated_at,
          paused: options.paused === true,
          problem: fakeTask.problemOf(fake),
        })),
      usage_limit_resets_at: undefined,
      claude_usage: undefined,
    };
  };

  projects.forEach((project) =>
    project.tasks.filter((task) => task.task.agent_running).forEach((task) => drive(project.name, task.task.slug)),
  );

  return {
    board: () =>
      answerLater({ verb: "board", args: [] }, (): ProjectBoard[] =>
        projects.map((project) => ({
          name: project.name,
          repository: project.repository,
          readiness: readiness.get(project.name) ?? { ready: true, missing: [] },
          tasks: project.tasks
            .filter((task) => !fakeTask.isArchived(task, now()))
            .map((task) => viewOf(task, now())),
          error: undefined,
        })),
      ),
    task: (project, slug) =>
      answerLater({ verb: "task", args: [project, slug] }, () => {
        const fake = find(project, slug);
        const { questions, findings, history, plan_files, plan_source, sessions, attachments } = fake;
        return { task: { ...viewOf(fake, now()), attachments }, questions, findings, history, plan_files, ...(plan_source && { plan_source }), sessions, attachments };
      }),
    add: (project, description, slug, autoBuild) =>
      answerLater({ verb: "add", args: [project, description, slug, autoBuild] }, () => {
        const existing = projects.find((candidate) => candidate.name === project)?.tasks ?? [];
        const taken = existing.map((task) => task.task.slug);
        const number = Math.max(0, ...existing.map((task) => task.task.number ?? 0)) + 1;
        const created = fakeTask.createTask(description, slug, taken, now(), number, autoBuild);
        replaceTasks(project, (tasks) => [...tasks, created]);
        // As the server answers it: being titled. The fake has no title
        // agent, so on the board the title is given up at once.
        return { ...viewOf(created, now()), title_pending: true };
      }),
    edit: (project, slug, description) =>
      answerLater({ verb: "edit", args: [project, slug, description] }, () => change(project, slug, (task) => fakeTask.edit(task, description, now()))),
    plan: (project, slug) => answerLater({ verb: "plan", args: [project, slug] }, () => move(project, slug, (task) => fakeTask.plan(task, project, now()))),
    build: (project, slug) => answerLater({ verb: "build", args: [project, slug] }, () => move(project, slug, (task) => fakeTask.build(task, now()))),
    feedback: (project, slug, text) =>
      answerLater({ verb: "feedback", args: [project, slug, text] }, () => move(project, slug, (task) => fakeTask.feedback(task, text, now()))),
    answer: (project, slug, given) =>
      answerLater({ verb: "answer", args: [project, slug, given] }, () => move(project, slug, (task) => fakeTask.answer(task, given, now()))),
    close: (project, slug) => answerLater({ verb: "close", args: [project, slug] }, () => change(project, slug, (task) => fakeTask.close(task, now()))),
    cancel: (project, slug, discardWork) =>
      answerLater({ verb: "cancel", args: [project, slug, discardWork] }, () => change(project, slug, (task) => fakeTask.cancel(task, discardWork, now()))),
    remove: (project, slug) =>
      answerLater({ verb: "remove", args: [project, slug] }, () => {
        fakeTask.ensureRemovable(find(project, slug));
        replaceTasks(project, (tasks) => tasks.filter((task) => task.task.slug !== slug));
      }),
    attach: (project, slug, image) =>
      answerLater({ verb: "attach", args: [project, slug, image] }, () => {
        change(project, slug, (task) => fakeTask.attach(task, project, image));
        const { attachments } = find(project, slug);
        return attachments[attachments.length - 1] as Attachment;
      }),
    detach: (project, slug, name) => answerLater({ verb: "detach", args: [project, slug, name] }, () => change(project, slug, (task) => fakeTask.detach(task, name))),
    attachment: (project, slug, name) =>
      answerLater({ verb: "attachment", args: [project, slug, name] }, () => {
        const image = find(project, slug).images[name];
        if (!image) {
          throw new Refusal(`attachment '${name}' not found for task '${slug}'`);
        }
        return image;
      }),
    run: (project, slug) =>
      answerLater({ verb: "run", args: [project, slug] }, () => {
        if (find(project, slug).task.waits_on !== "agent") {
          return;
        }
        change(project, slug, (task) => fakeTask.startAgent(task, now()));
        drive(project, slug);
      }),
    gate: (project, slug) =>
      answerLater({ verb: "gate", args: [project, slug] }, (): GateCheck[] => {
        const failed = find(project, slug).task.failed_checks?.split(", ") ?? [];
        return ["questions answered", "work committed", "build", "test", "lint"].map((name) => ({
          name,
          passed: !failed.includes(name),
          detail: failed.includes(name) ? fakeTask.LINT_OUTPUT : "",
        }));
      }, delays.checks),
    log: (project, slug, name) =>
      answerLater({ verb: "log", args: [project, slug, name] }, () => {
        const session = find(project, slug).sessions.find((candidate) => candidate.log === name);
        if (!session) {
          throw new Refusal(`log '${name}' not found for task '${slug}'`);
        }
        return `{"type":"system","subtype":"init","phase":"${session.phase}"}\n{"type":"result","result":"${session.outcome ?? "done"}"}\n`;
      }),
    followLog: (project, slug, name, listener, tail) => {
      received.push({ verb: "followLog", args: [project, slug, name, listener, tail] });
      const key = logKey(project, slug, name);
      let timer: ReturnType<typeof setTimeout>;
      /** The lines left to send, one at a time, then the end of a log no
       * agent writes to any more, or else what its agent writes next. */
      const send = (left: string[]) => {
        const [next, ...rest] = left;
        if (next !== undefined) {
          listener.line(next);
          timer = setTimeout(() => send(rest), delays.line);
        } else if (exists(project, slug) && fakeTask.atWork(find(project, slug), name)) {
          followers.set(key, new Set([...(followers.get(key) ?? []), listener]));
        } else {
          listener.end();
        }
      };
      let stopped = false;
      const start = () => {
        if (stopped) {
          return;
        }
        try {
          const refusal = refusals.get("followLog");
          if (refusal) {
            throw refusal;
          }
          const lines = fakeTask.logOf(find(project, slug), name);
          // Only the lines written so far are cut by a tail.
          const sofar = [...lines, ...(written.get(key) ?? [])];
          send(tail === undefined ? sofar : sofar.slice(Math.max(0, sofar.length - tail)));
        } catch (error) {
          listener.fail(messageOf(error));
        }
      };
      timer = setTimeout(() => (held.has("followLog") ? waiting.push({ verb: "followLog", answer: start }) : start()), delays.answer);
      return () => {
        stopped = true;
        clearTimeout(timer);
        followers.get(key)?.delete(listener);
      };
    },
    archive: (project, query) =>
      answerLater({ verb: "archive", args: [project, query] }, () => fakeTask.archiveOf(projects.find((candidate) => candidate.name === project)?.tasks ?? [], query ?? {}, now())),
    archiveStats: (project) =>
      answerLater({ verb: "archiveStats", args: [project] }, () => fakeTask.archiveStatsOf(projects.find((candidate) => candidate.name === project)?.tasks ?? [], now())),
    timeline: (project, slug) => answerLater({ verb: "timeline", args: [project, slug] }, () => fakeTask.timelineOf(find(project, slug))),
    activity: (project, page) =>
      answerLater({ verb: "activity", args: [project, page] }, () => {
        const before = page?.before === undefined ? Infinity : Date.parse(page.before);
        const tasks = projects.find((candidate) => candidate.name === project)?.tasks ?? [];
        const entries = tasks
          .flatMap(fakeTask.activityOf)
          .filter((activity) => Date.parse(activity.entry.at) < before)
          .sort((a, b) => Date.parse(b.entry.at) - Date.parse(a.entry.at) || a.task.localeCompare(b.task))
          .slice(0, page?.limit ?? 50);
        const full = page?.limit !== undefined && entries.length === page.limit;
        return { entries, earlierFrom: full ? entries.at(-1)?.entry.at : undefined };
      }),
    scheduler: () => answerLater({ verb: "scheduler", args: [] }, schedulerStatus),
    moveInQueue: (project, task, position) =>
      answerLater({ verb: "moveInQueue", args: [project, task, position] }, () => {
        const { queue } = schedulerStatus();
        const moved = queue.find((entry) => sameTask(entry, { project, task }));
        if (!moved) {
          throw new Refusal(`task '${task}' of '${project}' is not in the queue`);
        }
        const others = queue.filter((entry) => entry !== moved);
        queueOrder = [...others.slice(0, position), moved, ...others.slice(position)].map((entry) => ({ project: entry.project, task: entry.task }));
        changed();
      }),
    comments: (project, slug) =>
      answerLater({ verb: "comments", args: [project, slug] }, (): readonly Comment[] => {
        find(project, slug);
        return comments.get(commentsKey(project, slug)) ?? [];
      }),
    setRoute: (project, slug, route) =>
      answerLater({ verb: "setRoute", args: [project, slug, route] }, () => {
        change(project, slug, (current) => fakeTask.setRoute(current, route, now()));
        return viewOf(find(project, slug), now());
      }),
    approve: (project, slug) =>
      answerLater({ verb: "approve", args: [project, slug] }, () => {
        // As the factory does: it posts `/approve` on the pull request and
        // answers the task as it is; its next check moves the task on.
        const approving = find(project, slug);
        fakeTask.ensureApprovable(approving);
        const key = commentsKey(project, slug);
        const said = comments.get(key) ?? [];
        comments.set(key, [...said, { id: `C${said.length + 1}`, kind: "conversation", author: "you", bot: false, body: APPROVE, created_at: now().toISOString() }]);
        changed();
        if (delays.check !== undefined) {
          setTimeout(() => exists(project, slug) && checkPullRequest(project, slug), delays.check);
        }
        return viewOf(approving, now());
      }),
    onChange: (onChange) => {
      listeners.add(onChange);
      return () => listeners.delete(onChange);
    },
    calls: <V extends Verb>(...verbs: V[]) =>
      received.filter((call): call is Extract<FactoryCall, { verb: V }> =>
        verbs.length === 0 ? WRITES.includes(call.verb) : (verbs as Verb[]).includes(call.verb),
      ),
    refuse: (verb, error) => {
      refusals.set(verb, error);
    },
    allow: (verb) => {
      refusals.delete(verb);
    },
    hold: (verb) => {
      held.add(verb);
    },
    release: (verb, order = "as-asked") => {
      held.delete(verb);
      const released = waiting.filter((each) => each.verb === verb);
      waiting = waiting.filter((each) => each.verb !== verb);
      (order === "newest-first" ? released.toReversed() : released).forEach((each) => each.answer());
    },
    finishAgent,
    mergePullRequest: (project, slug) => {
      change(project, slug, fakeTask.mergePullRequest);
    },
    checkPullRequest,
    setProblem: (project, slug, problem) => {
      change(project, slug, (task) => ({ ...task, task: { ...task.task, problem } }));
    },
    setTitle: (project, slug, title) => {
      change(project, slug, (task) => ({ ...task, task: { ...task.task, title } }));
    },
    setTask: (project, slug, task) => {
      change(project, slug, (current) => ({ ...current, task: { ...current.task, ...task } }));
    },
    setDetail: (project, slug, detail) => {
      change(project, slug, (current) => ({ ...current, ...detail }));
    },
    setComments: (project, slug, said) => {
      comments.set(commentsKey(project, slug), said);
      changed();
    },
    setScheduler: (status) => {
      scheduled = status;
      changed();
    },
    setReadiness: (project, set) => {
      readiness.set(project, set);
      changed();
    },
    writeLog: (project, slug, name, line) => {
      const key = logKey(project, slug, name);
      written.set(key, [...(written.get(key) ?? []), line]);
      followers.get(key)?.forEach((listener) => listener.line(line));
    },
    breakLog: (project, slug, name, message) => {
      const key = logKey(project, slug, name);
      const broken = followers.get(key) ?? new Set();
      followers.delete(key);
      broken.forEach((listener) => listener.fail(message));
    },
    following: (project, slug, name) => followers.get(logKey(project, slug, name))?.size ?? 0,
  };
}

/** The task as the server shows it: with what it works out from the rest
 * (its build's progress, whether it is archived, its cost) and the names
 * of its images. */
function viewOf(fake: FakeTask, now: Date): Task {
  return {
    ...fake.task,
    plan_progress: buildProgress(fake),
    archived: fakeTask.isArchived(fake, now),
    comments_waiting: fake.task.comments_waiting ?? 0,
    cost_usd: fakeTask.usageOf(fake).costUsd,
    ...(fake.attachments.length > 0 && { attachment_names: fake.attachments.map((attachment) => attachment.name) }),
  };
}

/** How far a building task's build has got, as the factory reads it from
 * its task list; undefined for a task in another phase or without one. */
function buildProgress(fake: FakeTask): PlanProgress | undefined {
  if (fake.task.phase !== "building") {
    return undefined;
  }
  const taskList = fake.plan_files.find((file) => planFileName(file.path, fake.task.plan) === "tasks.md");
  return taskList && taskListProgress(taskList.markdown);
}

/** A task of a project, by their names. */
interface TaskKey {
  project: string;
  task: string;
}

function sameTask(a: TaskKey, b: TaskKey): boolean {
  return a.project === b.project && a.task === b.task;
}

function logKey(project: string, slug: string, name: string): string {
  return JSON.stringify([project, slug, name]);
}

function commentsKey(project: string, slug: string): string {
  return JSON.stringify([project, slug]);
}
